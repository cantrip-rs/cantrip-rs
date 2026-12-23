use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{1}{U}, Sacrifice this creature: Counter target creature spell." (CR 602.2, 701.21a): the creature is sacrificed as the cost
/// is paid; a creature spell is the only kind of spell it can counter. Defender comes from the JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{U}").and(SACRIFICE_THIS),
        effects::counter_first_target,
        "{1}{U}, Sacrifice this creature: Counter target creature spell.",
    )
    .targets(&[targets::CREATURE_SPELL])],
    ..oracle::SOULSWORN_JURY
};
