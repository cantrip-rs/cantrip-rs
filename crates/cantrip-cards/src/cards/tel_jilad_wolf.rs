use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature becomes blocked by an artifact creature" (CR 509.3d): once for each creature blocking it that is an
/// artifact as the block happens.
fn becomes_blocked_by_an_artifact_creature(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    triggers::becomes_blocked_by_a_creature(q, asker, event)
        .filter(|fired| fired.subject.object().is_some_and(|blocker| q.chars(blocker).is(CardType::Artifact)))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BLOCKS, becomes_blocked_by_an_artifact_creature),
        effects::pump_self::<3, 3>,
        "Whenever this creature becomes blocked by an artifact creature, this creature gets +3/+3 until end of turn.",
    )],
    ..oracle::TEL_JILAD_WOLF
};
