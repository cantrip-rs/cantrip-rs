use cantrip_api::*;
use cantrip_mechanics::{effects, rampage};
use cantrip_oracle as oracle;

/// "Target creature blocking it": a creature that is blocking this creature, not any other blocker (CR 115.1, 509.1).
fn creature_blocking_it(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if q.creatures_blocking(asker.source).contains(&id))
}

const CREATURE_BLOCKING_IT: TargetSpec = target(creature_blocking_it);

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::BECAME_BLOCKED, rampage::this_becomes_blocked),
        effects::damage_first_target::<1>,
        "Whenever this creature becomes blocked, it deals 1 damage to target creature blocking it.",
    )
    .targets(&[CREATURE_BLOCKING_IT])],
    ..oracle::GOBLIN_JAVELINEER
};
