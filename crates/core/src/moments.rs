//! Most-replayed section lookup and bounded result caching for Best Part.

use crate::db::{now_secs, Db};
use innertube::clients::YouTubeClient;
use innertube::{transport::Error, InnerTube};

/// Look up the peak once per video id. Successful misses are cached briefly; network and API
/// failures are returned without writing anything so a later playback can retry.
pub async fn best_part(
    db: &Db,
    it: &InnerTube,
    client: &YouTubeClient,
    video_id: &str,
    expected_duration_secs: f64,
) -> Result<Option<f64>, Error> {
    if !expected_duration_secs.is_finite()
        || expected_duration_secs < 30.0
        || db.private_session()
        || db.get_setting("best_part").as_deref() == Some("false")
    {
        return Ok(None);
    }
    let now = now_secs();
    if let Some(cached) = db.cached_best_part(video_id, expected_duration_secs, now) {
        return Ok(cached);
    }

    let Some(graph) = it.heatmap(client, video_id).await? else {
        // A missing entity can be a transient or changed WEB response, not a successful negative.
        // Do not poison the persistent cache for seven days; a later playback can retry it.
        tracing::debug!(video_id, "Best Part: YouTube WEB response had no usable heatmap entity");
        return Ok(None);
    };
    // The same id can appear in a different cut. Don't poison its cache with metadata that does not
    // describe this exact playback duration.
    if !graph.fits(expected_duration_secs) {
        tracing::debug!(
            video_id,
            expected_duration_secs,
            graph_duration_secs = graph.duration_secs,
            "Best Part: YouTube returned a heatmap for a different cut"
        );
        return Ok(None);
    }

    let target = graph.best_part_secs;
    tracing::debug!(video_id, duration_secs = expected_duration_secs, target_secs = ?target, "Best Part: replay graph parsed");
    db.store_best_part(video_id, expected_duration_secs, target, now);
    Ok(target)
}
