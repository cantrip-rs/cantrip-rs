use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        effects::target_creature_gets_plus_x_x_for_this_power,
        "{T}: Target creature gets +X/+X until end of turn, where X is this creature's power.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::AURIOK_BLADEWARDEN
};
