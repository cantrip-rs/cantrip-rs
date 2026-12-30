use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{R}: This creature gets +2/-2 until end of turn."
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{R}"), effects::this_gets::<2, -2>, "{R}: This creature gets +2/-2 until end of turn.")],
    ..oracle::FLOWSTONE_WYVERN
};
