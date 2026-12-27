use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{X}").and(TAP),
        effects::target_creature_cant_be_blocked_this_turn,
        "{X}, {T}: Target creature with power X or less can't be blocked this turn.",
    )
    .targets(&[targets::CREATURE_WITH_POWER_X_OR_LESS])
    .targets_after_x()],
    ..oracle::MINAMO_SIGHTBENDER
};
