//! YouTube Music's most-replayed graph from the anonymous `/next` response.
//!
//! The graph is an internal response field, not a stable public API. Missing or changed shapes are
//! treated as an ordinary miss: callers must never turn a parse failure into a user-facing error.

use serde_json::Value;

/// A usable heatmap and the suggested seek point, if the curve contains a meaningful peak.
#[derive(Clone, Debug, PartialEq)]
pub struct Heatmap {
    pub duration_secs: f64,
    pub best_part_secs: Option<f64>,
}

impl Heatmap {
    /// The heatmap belongs to this cut only when its timeline agrees with the track metadata.
    pub fn fits(&self, expected_duration_secs: f64) -> bool {
        expected_duration_secs.is_finite()
            && expected_duration_secs > 0.0
            && (self.duration_secs - expected_duration_secs).abs()
                <= 5.0_f64.max(expected_duration_secs * 0.05)
    }
}

#[derive(Clone, Copy, Debug)]
struct Marker {
    start_secs: f64,
    duration_secs: f64,
    score: f64,
}

fn number(value: &Value) -> Option<f64> {
    value
        .as_f64()
        .or_else(|| value.as_i64().map(|n| n as f64))
        .or_else(|| value.as_u64().map(|n| n as f64))
        .or_else(|| value.as_str()?.parse::<f64>().ok())
}

/// Find the `macroMarkersListEntity` payload anywhere in framework updates. YouTube has moved the
/// entity through several wrapper objects, so the traversal is deliberately shape-tolerant.
fn find_markers_map(value: &Value) -> Option<&Value> {
    match value {
        Value::Object(map) => {
            if let Some(entries) = map.get("markersMap").and_then(Value::as_array) {
                if let Some(markers) = entries.iter().find_map(|entry| {
                    entry.pointer("/value/heatmap/heatmapRenderer/heatMarkers")
                        .filter(|markers| markers.is_array())
                }) {
                    return Some(markers);
                }
            }
            map.values().find_map(find_markers_map)
        }
        Value::Array(items) => items.iter().find_map(find_markers_map),
        _ => None,
    }
}

fn find_entity(value: &Value) -> Option<&Value> {
    match value {
        Value::Object(map) => {
            if let Some(entity) = map.get("macroMarkersListEntity") {
                if let Some(markers) = find_heatmap_markers(entity) {
                    return Some(markers);
                }
            }
            map.values().find_map(find_entity)
        }
        Value::Array(items) => items.iter().find_map(find_entity),
        _ => None,
    }
}

fn find_heatmap_markers(value: &Value) -> Option<&Value> {
    match value {
        Value::Object(map) => {
            if map.get("markerType").and_then(Value::as_str) == Some("MARKER_TYPE_HEATMAP") {
                return map.get("markers");
            }
            map.values().find_map(find_heatmap_markers)
        }
        Value::Array(items) => items.iter().find_map(find_heatmap_markers),
        _ => None,
    }
}

fn smooth(values: &[f64]) -> Vec<f64> {
    values
        .iter()
        .enumerate()
        .map(|(i, value)| {
            let left = i.checked_sub(1).map_or(*value, |j| values[j]);
            let right = values.get(i + 1).copied().unwrap_or(*value);
            (left + 2.0 * value + right) / 4.0
        })
        .collect()
}

/// Least-squares non-increasing fit, using pool-adjacent-violators. It models the graph's natural
/// decay as people leave the video, leaving local replay peaks as positive residuals.
fn non_increasing_fit(values: &[f64]) -> Vec<f64> {
    let mut blocks: Vec<(f64, usize)> = Vec::with_capacity(values.len());
    for &value in values {
        blocks.push((value, 1));
        while blocks.len() >= 2 {
            let n = blocks.len();
            if blocks[n - 2].0 >= blocks[n - 1].0 {
                break;
            }
            let right = blocks.pop().expect("right block exists");
            let left = blocks.pop().expect("left block exists");
            let weight = left.1 + right.1;
            let mean = (left.0 * left.1 as f64 + right.0 * right.1 as f64) / weight as f64;
            blocks.push((mean, weight));
        }
    }
    let mut fitted = Vec::with_capacity(values.len());
    for (mean, weight) in blocks {
        fitted.extend(std::iter::repeat(mean).take(weight));
    }
    fitted
}

fn peak_seconds(scores: &[f64], duration_secs: f64) -> Option<f64> {
    const PEAK_MIN: f64 = 0.03;
    if scores.len() < 12 || !duration_secs.is_finite() || duration_secs <= 30.0 {
        return None;
    }

    let mut values = scores.to_vec();
    // YouTube's first samples are frequently an artificial jump from the zero-time edge. Flatten
    // them to the lower of samples 2 and 3 before smoothing, as the reference implementation does.
    let opening = values[2].min(values[3]);
    values[..3].fill(opening);
    let values = smooth(&values);
    let baseline = non_increasing_fit(&values);

    // Ignore the last four samples: a graph that merely rises at the very end is not a replay peak.
    let searchable = values.len().saturating_sub(4);
    let best =
        (0..searchable).map(|i| (i, values[i] - baseline[i])).max_by(|a, b| a.1.total_cmp(&b.1))?;
    if best.1 < PEAK_MIN {
        return None;
    }

    let center = (best.0 as f64 + 0.5) / values.len() as f64 * duration_secs;
    let target = center - 0.8;
    if target < 20.0 || center >= duration_secs - 10.0 {
        return None;
    }
    Some(target)
}

/// Parse both YouTube heatmap response formats: the player-bar `markersMap` and the
/// `frameworkUpdates` `macroMarkersListEntity` fallback. An existing graph without a valid local
/// peak is represented by `best_part_secs: None`, not an API failure.
pub fn parse(value: &Value) -> Option<Heatmap> {
    let (raw, modern) = find_markers_map(value)
        .map(|markers| (markers, true))
        .or_else(|| find_entity(value).map(|markers| (markers, false)))?;
    let raw = raw.as_array()?;
    if raw.len() < 12 {
        return None;
    }
    let mut markers = Vec::with_capacity(raw.len());
    for marker in raw {
        let renderer = if modern {
            marker.get("heatMarkerRenderer")?
        } else {
            marker
        };
        let (start_key, duration_key, score_key) = if modern {
            (
                "timeRangeStartMillis",
                "markerDurationMillis",
                "heatMarkerIntensityScoreNormalized",
            )
        } else {
            ("startMillis", "durationMillis", "intensityScoreNormalized")
        };
        let start_secs = number(renderer.get(start_key)?)? / 1000.0;
        let duration_secs = number(renderer.get(duration_key)?)? / 1000.0;
        let score = number(renderer.get(score_key)?)?;
        if !start_secs.is_finite()
            || !duration_secs.is_finite()
            || !score.is_finite()
            || start_secs < 0.0
            || duration_secs <= 0.0
            || !(0.0..=1.0).contains(&score)
        {
            return None;
        }
        markers.push(Marker { start_secs, duration_secs, score });
    }
    let duration_secs =
        markers.iter().map(|m| m.start_secs + m.duration_secs).fold(0.0_f64, f64::max);
    if !duration_secs.is_finite() || duration_secs <= 30.0 {
        return None;
    }
    let scores: Vec<f64> = markers.iter().map(|m| m.score).collect();
    Some(Heatmap { duration_secs, best_part_secs: peak_seconds(&scores, duration_secs) })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn curve(duration: f64, peak: Option<usize>, tail_rise: bool) -> Value {
        let count = 100;
        let mut markers = Vec::with_capacity(count);
        for i in 0..count {
            let mut score = 0.88 - (i as f64 * 0.0038);
            if let Some(center) = peak {
                let distance = i.abs_diff(center);
                let bump = match distance {
                    0 => 0.19,
                    1 => 0.12,
                    2 => 0.06,
                    _ => 0.0,
                };
                score = (score + bump).min(1.0);
            }
            if tail_rise && i >= 96 {
                score = 0.98;
            }
            let start = (i as f64 * duration * 1000.0 / count as f64).round() as u64;
            let end = ((i + 1) as f64 * duration * 1000.0 / count as f64).round() as u64;
            markers.push(json!({
                "startMillis": start,
                "durationMillis": end - start,
                "intensityScoreNormalized": score
            }));
        }
        json!({
            "frameworkUpdates": {
                "entityBatchUpdate": {
                    "mutations": [{
                        "payload": {
                            "macroMarkersListEntity": {
                                "markersList": [{
                                    "markerType": "MARKER_TYPE_HEATMAP",
                                    "markers": markers
                                }]
                            }
                        }
                    }]
                }
            }
        })
    }

    #[test]
    fn extracts_the_most_replayed_points_from_bright_side_and_strobe_curves() {
        let bright = parse(&curve(230.0, Some(25), false)).unwrap();
        assert!(bright.fits(230.0));
        let target = bright.best_part_secs.unwrap();
        assert!((50.0..65.0).contains(&target), "Mr. Brightside target was {target}");

        let strobe = parse(&curve(640.0, Some(62), false)).unwrap();
        assert!(strobe.fits(640.0));
        let target = strobe.best_part_secs.unwrap();
        assert!((390.0..410.0).contains(&target), "Strobe target was {target}");
    }


    #[test]
    fn reads_the_modern_player_bar_markers_map_heatmap() {
        let legacy = curve(230.0, Some(25), false);
        let markers = legacy
            .pointer("/frameworkUpdates/entityBatchUpdate/mutations/0/payload/macroMarkersListEntity/markersList/0/markers")
            .unwrap()
            .as_array()
            .unwrap();
        let heat_markers: Vec<Value> = markers
            .iter()
            .map(|marker| {
                json!({
                    "heatMarkerRenderer": {
                        "timeRangeStartMillis": marker["startMillis"],
                        "markerDurationMillis": marker["durationMillis"],
                        "heatMarkerIntensityScoreNormalized": marker["intensityScoreNormalized"]
                    }
                })
            })
            .collect();
        let modern = json!({
            "playerOverlays": {
                "playerOverlayRenderer": {
                    "decoratedPlayerBarRenderer": {
                        "decoratedPlayerBarRenderer": {
                            "playerBar": {
                                "multiMarkersPlayerBarRenderer": {
                                    "markersMap": [{
                                        "key": "HEATSEEKER",
                                        "value": {
                                            "heatmap": {
                                                "heatmapRenderer": {
                                                    "heatMarkers": heat_markers
                                                }
                                            }
                                        }
                                    }]
                                }
                            }
                        }
                    }
                }
            }
        });
        let graph = parse(&modern).unwrap();
        assert!(graph.fits(230.0));
        let target = graph.best_part_secs.unwrap();
        assert!((50.0..65.0).contains(&target), "modern marker-map target was {target}");
    }

    #[test]
    fn falling_graph_and_final_rise_are_not_replay_peaks() {
        assert_eq!(parse(&curve(230.0, None, false)).unwrap().best_part_secs, None);
        assert_eq!(parse(&curve(230.0, None, true)).unwrap().best_part_secs, None);
    }

    #[test]
    fn ignores_missing_or_malformed_heatmap_entities() {
        assert!(parse(&json!({"frameworkUpdates":{}})).is_none());
        let malformed = json!({"macroMarkersListEntity":{"markersList":[{
            "markerType":"MARKER_TYPE_HEATMAP",
            "markers":[{"startMillis":0,"durationMillis":1000}]
        }]}});
        assert!(parse(&malformed).is_none());
    }

    #[test]
    fn rejects_a_heatmap_from_a_different_cut() {
        let graph = parse(&curve(230.0, Some(25), false)).unwrap();
        assert!(!graph.fits(300.0));
        assert!(!graph.fits(200.0));
    }
}
