//! 依据已经裁剪的本步事件播放发牌、换位与翻航线。不从牌库推断动画内容。
use alloc::format;
use plugin_sdk::{CueBuilder, PresentationBuilder, abi::*};

pub(crate) fn presentation(viewer: &ViewerContext, events: &[GameEvent]) -> Option<Presentation> {
    let mut sequence = PresentationBuilder::new(format!("lifeboat-{}", events.last()?.seq));
    for event in events {
        let p = &event.payload;
        let actor = event.actor_id.as_deref();
        let cue = match (event.event_type.as_str(), actor) {
            ("received", Some(id))
                if viewer.access == ViewerAccess::Player && viewer.viewer_id == id =>
            {
                CueBuilder::new(MotionKind::Deliver)
                    .subject(MotionSubject::asset(
                        p["asset"].as_str()?,
                        Some(p["name"].as_str()?.into()),
                    ))
                    .to(BoardAnchor::zone("hand"))
                    .face(CardFace::Up)
            }
            _ if event.visibility != VisibilityScope::Public => continue,
            ("item_shown", Some(id)) => CueBuilder::new(MotionKind::Flip)
                .subject(MotionSubject::asset(
                    p["asset"].as_str()?,
                    Some(p["name"].as_str()?.into()),
                ))
                .from(BoardAnchor::seat(id))
                .to(BoardAnchor::instance(p["anchor"].as_str()?))
                .face(CardFace::Up),
            ("swapped", Some(id)) => CueBuilder::new(MotionKind::Swap)
                .from(BoardAnchor::seat(id))
                .to(BoardAnchor::seat(p["to"].as_str()?)),
            ("course_revealed" | "signal_course", _) => CueBuilder::new(MotionKind::Flip)
                .subject(MotionSubject::asset(
                    format!("nav-{:02}", p["course"].as_u64()?),
                    Some("航行牌".into()),
                ))
                .from(BoardAnchor::pile("navigation"))
                .to(BoardAnchor::zone("sea"))
                .face(CardFace::Up),
            ("thirst_resolved" | "overboard_resolved", Some(id))
                if p["wounds_added"].as_u64().unwrap_or(0) > 0 =>
            {
                CueBuilder::new(MotionKind::Float)
                    .to(BoardAnchor::seat(id))
                    .title(format!("受伤 +{}", p["wounds_added"]))
            }
            ("swept_away", Some(id)) => CueBuilder::new(MotionKind::Eliminate)
                .to(BoardAnchor::seat(id))
                .title("沉海"),
            _ => continue,
        };
        sequence.push(cue);
    }
    sequence.build()
}
