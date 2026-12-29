use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature becomes blocked by an artifact creature" (CR 509.3d, 603.2): each blocker that is an artifact as it blocks.
fn becomes_blocked_by_artifact_creature(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::becomes_blocked_by_a_creature(q, asker, event)?;
    matches!(event.becomes_blocked_by(), Some((blocker, _)) if q.chars(blocker).is(CardType::Artifact)).then_some(fired)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BLOCKS, becomes_blocked_by_artifact_creature),
        effects::destroy_subject,
        "Whenever this creature becomes blocked by an artifact creature, destroy that creature.",
    )],
    ..oracle::OGRE_LEADFOOT
};
