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
        db.store_best_part(video_id, expected_duration_secs, None, now);
        return Ok(None);
    };
    // The same id can appear in a different cut. Don't poison its cache with metadata that does not
    // describe this exact playback duration.
    if !graph.fits(expected_duration_secs) {
        return Ok(None);
    }

    let target = graph.best_part_secs;
    db.store_best_part(video_id, expected_duration_secs, target, now);
    Ok(target)
}
