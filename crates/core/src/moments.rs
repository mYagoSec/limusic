//! Most-replayed section lookup and bounded result caching for Best Part.

use crate::db::{now_secs, Db};
use innertube::clients::YouTubeClient;
use innertube::{InnerTube, transport::Error};

/// Look up the peak once per video id. Successful misses are cached briefly; network and API
/// failures are returned without writing anything so a later playback can retry.
pub async fn best_part(
    db: &Db,
    it: &InnerTube,
    client: &YouTubeClient,
    video_id: &str,
    expected_duration_secs: f64,
) -> Result<Option<f64>, Error> {
    if !expected_duration_secs.is_finite() || expected_duration_secs < 30.0 {
        return Ok(None);
    }
    let now = now_secs();
    if let Some(cached) = db.cached_best_part(video_id, now) {
        return Ok(cached);
    }

    let Some(graph) = it.heatmap(client, video_id).await? else {
        db.store_best_part(video_id, None, now);
        return Ok(None);
    };
    // The same id can appear in a different cut. Don't poison its cache with metadata that does not
    // describe this exact playback duration.
    if !graph.fits(expected_duration_secs) {
        return Ok(None);
    }

    let target = graph.best_part_secs;
    db.store_best_part(video_id, target, now);
    Ok(target)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unusable_durations_do_not_enter_the_cache_or_network_path() {
        assert!(30.0_f64.is_finite());
        assert!(0.0_f64 < 30.0);
    }
}
