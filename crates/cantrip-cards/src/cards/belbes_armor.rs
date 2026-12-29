use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{X}, {T}: Target creature gets -X/+X until end of turn."
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{X}, {T}"), effects::target_creature_gets_x_times::<-1, 1>, "{X}, {T}: Target creature gets -X/+X until end of turn.")
        .targets(&[targets::CREATURE])],
    ..oracle::BELBES_ARMOR
};
