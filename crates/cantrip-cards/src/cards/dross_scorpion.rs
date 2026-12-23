use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature or another artifact creature dies" (CR 700.4, 603.10a): this creature whatever it is as it dies (CR
/// 700.7), or any player's permanent that last was both an artifact and a creature on the battlefield. Each death is its own trigger.
fn this_or_another_artifact_creature_dies(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let artifact_creature = |q: &dyn Query, id| q.chars(id).is(CardType::Artifact) && q.chars(id).is(CardType::Creature);
    triggers::dying(q, source, triggers::Which::ThisOrAnother, event, artifact_creature)?;
    Fired::PLAIN
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::ZONE_CHANGE, this_or_another_artifact_creature_dies),
        effects::may_untap_target,
        "Whenever this creature or another artifact creature dies, you may untap target artifact.",
    )
    .targets(&[targets::ARTIFACT])],
    ..oracle::DROSS_SCORPION
};
