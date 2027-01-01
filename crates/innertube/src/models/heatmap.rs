//! YouTube's most-replayed graph from the anonymous youtube.com WEB `/next` response.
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

pub(crate) fn has_heatmap_entity(value: &Value) -> bool {
    find_entity(value).is_some()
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

const PEAK_MIN: f64 = 0.03;
const BEST_PART_LEAD_SECS: f64 = 0.8;
const BEST_PART_MIN_SECS: f64 = 20.0;
const BEST_PART_END_GUARD_SECS: f64 = 10.0;

fn peak_seconds(scores: &[f64], duration_secs: f64) -> Option<f64> {
    if scores.len() < 8 || !duration_secs.is_finite() || duration_secs <= 30.0 {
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

    // Each marker represents an interval, so its detected point is the interval's center, as in
    // BitChord. Start the seek 800 ms before it, matching BitChord's preview lead.
    let peak_secs = (best.0 as f64 + 0.5) / values.len() as f64 * duration_secs;
    let target_secs = peak_secs - BEST_PART_LEAD_SECS;
    if target_secs < BEST_PART_MIN_SECS || duration_secs - target_secs <= BEST_PART_END_GUARD_SECS {
        return None;
    }

    Some(target_secs)
}

/// Parse YouTube's `frameworkUpdates...macroMarkersListEntity` graph from `/next`.
/// A graph without a meaningful local peak is a successful result with `best_part_secs: None`.
pub fn parse(value: &Value) -> Option<Heatmap> {
    let raw = find_entity(value)?.as_array()?;
    if raw.len() < 8 {
        return None;
    }
    let mut markers = Vec::with_capacity(raw.len());
    for renderer in raw {
        let start_secs = number(renderer.get("startMillis")?)? / 1000.0;
        let duration_secs = number(renderer.get("durationMillis")?)? / 1000.0;
        let score = number(renderer.get("intensityScoreNormalized")?)?;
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
                                "markersList": {
                                    "markerType": "MARKER_TYPE_HEATMAP",
                                    "markers": markers
                                }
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
        assert!((target - 57.85).abs() < 0.01, "Mr. Brightside target was {target}");

        let strobe = parse(&curve(640.0, Some(62), false)).unwrap();
        assert!(strobe.fits(640.0));
        let target = strobe.best_part_secs.unwrap();
        assert!((target - 399.2).abs() < 0.01, "Strobe target was {target}");
    }
    // Captured public WEB heatmap samples from real uploads, not synthetic curves.
    const REAL_MR_BRIGHTSIDE: [f64; 100] = [
        1.0, 0.7, 0.7, 0.71, 0.7, 0.69, 0.69, 0.68, 0.68, 0.69, 0.68, 0.68, 0.68, 0.68, 0.68, 0.68,
        0.67, 0.65, 0.65, 0.64, 0.64, 0.65, 0.66, 0.66, 0.68, 0.7, 0.73, 0.72, 0.71, 0.69, 0.67,
        0.66, 0.64, 0.62, 0.6, 0.58, 0.56, 0.55, 0.53, 0.55, 0.5, 0.49, 0.48, 0.49, 0.48, 0.47,
        0.47, 0.46, 0.46, 0.46, 0.46, 0.45, 0.45, 0.46, 0.45, 0.45, 0.45, 0.44, 0.43, 0.43, 0.43,
        0.43, 0.43, 0.43, 0.43, 0.44, 0.45, 0.46, 0.45, 0.45, 0.44, 0.43, 0.42, 0.41, 0.43, 0.39,
        0.37, 0.36, 0.35, 0.32, 0.3, 0.29, 0.28, 0.27, 0.26, 0.25, 0.24, 0.23, 0.22, 0.21, 0.2,
        0.23, 0.21, 0.16, 0.14, 0.12, 0.09, 0.06, 0.02, 0.0,
    ];
    const REAL_STROBE: [f64; 100] = [
        0.59, 0.43, 0.44, 0.45, 0.46, 0.46, 0.46, 0.46, 0.46, 0.47, 0.47, 0.48, 0.47, 0.48, 0.48, 0.48,
        0.49, 0.49, 0.49, 0.5, 0.5, 0.5, 0.51, 0.51, 0.52, 0.52, 0.51, 0.52, 0.52, 0.53, 0.54,
        0.54, 0.54, 0.55, 0.56, 0.58, 0.6, 0.6, 0.59, 0.6, 0.61, 0.62, 0.63, 0.63, 0.64, 0.66,
        0.66, 0.68, 0.69, 0.72, 0.75, 0.78, 0.83, 0.88, 0.89, 0.9, 0.92, 0.92, 0.93, 0.94, 0.95,
        0.96, 0.99, 1.0, 0.99, 0.9, 0.84, 0.81, 0.78, 0.74, 0.71, 0.68, 0.65, 0.63, 0.6, 0.58,
        0.56, 0.54, 0.52, 0.48, 0.45, 0.43, 0.4, 0.38, 0.35, 0.33, 0.3, 0.27, 0.23, 0.21, 0.18,
        0.16, 0.14, 0.13, 0.11, 0.09, 0.06, 0.04, 0.02, 0.0,
    ];

    fn real_sample_response(scores: &[f64], duration_secs: f64) -> Value {
        let markers: Vec<Value> = scores
            .iter()
            .enumerate()
            .map(|(i, score)| {
                let start =
                    (i as f64 * duration_secs * 1000.0 / scores.len() as f64).round() as u64;
                let end =
                    ((i + 1) as f64 * duration_secs * 1000.0 / scores.len() as f64).round() as u64;
                json!({
                    "startMillis": start.to_string(),
                    "durationMillis": (end - start).to_string(),
                    "intensityScoreNormalized": score
                })
            })
            .collect();
        json!({
            "frameworkUpdates": {
                "entityBatchUpdate": {
                    "mutations": [
                        {"payload": {"unrelatedEntity": {}}},
                        {"payload": {"macroMarkersListEntity": {"markersList": {
                            "markerType": "MARKER_TYPE_HEATMAP",
                            "markers": markers
                        }}}}
                    ]
                }
            }
        })
    }

    #[test]
    fn parses_real_youtube_heatmap_samples_and_finds_the_expected_sections() {
        let bright = parse(&real_sample_response(&REAL_MR_BRIGHTSIDE, 223.0))
            .expect("real Mr. Brightside replay graph");
        assert!(bright.fits(223.0));
        let bright_target = bright.best_part_secs.expect("chorus replay peak");
        assert!((55.0..62.0).contains(&bright_target), "Mr. Brightside target: {bright_target}");

        let strobe =
            parse(&real_sample_response(&REAL_STROBE, 635.0)).expect("real Strobe replay graph");
        assert!(strobe.fits(635.0));
        let strobe_target = strobe.best_part_secs.expect("drop replay peak");
        assert!((390.0..415.0).contains(&strobe_target), "Strobe target: {strobe_target}");
    }

    #[test]
    fn rejects_peaks_before_twenty_seconds_or_within_ten_seconds_of_the_end() {
        // 8.5% of 230 seconds, less the 800 ms lead, is before the allowed target.
        assert_eq!(parse(&curve(230.0, Some(8), false)).unwrap().best_part_secs, None);
        // The peak is after 20 seconds, but the resulting seek is less than 10 seconds from EOF.
        assert_eq!(parse(&curve(31.0, Some(80), false)).unwrap().best_part_secs, None);
    }

    #[test]
    fn falling_graph_and_final_rise_are_not_replay_peaks() {
        assert_eq!(parse(&curve(230.0, None, false)).unwrap().best_part_secs, None);
        assert_eq!(parse(&curve(230.0, None, true)).unwrap().best_part_secs, None);
    }

    #[test]
    fn ignores_missing_or_malformed_heatmap_entities() {
        assert!(parse(&json!({"frameworkUpdates":{}})).is_none());
        let malformed = json!({"macroMarkersListEntity":{"markersList":{
            "markerType":"MARKER_TYPE_HEATMAP",
            "markers":[{"startMillis":0,"durationMillis":1000}]
        }}});
        assert!(parse(&malformed).is_none());
    }

    #[test]
    fn rejects_a_heatmap_from_a_different_cut() {
        let graph = parse(&curve(230.0, Some(25), false)).unwrap();
        assert!(!graph.fits(300.0));
        assert!(!graph.fits(200.0));
    }
}
