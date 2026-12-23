use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target attacking historic creature" (CR 115.1, 700.6): an attacking creature, whoever controls it, that is legendary, an artifact or
/// a Saga.
fn attacking_historic_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::attacking_creature_filter(q, asker, t) && matches!(t, Target::Object(id) if triggers::is_historic(q, id))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_ATTACK,
        effects::target_creature_gets_and_gains_indestructible::<1, 1>,
        "Brave Heart \u{2014} Whenever you attack, target attacking historic creature gets +1/+1 and gains indestructible until end of turn.",
    )
    .targets(&[target(attacking_historic_creature)])],
    ..oracle::TEGAN_JOVANKA
};
