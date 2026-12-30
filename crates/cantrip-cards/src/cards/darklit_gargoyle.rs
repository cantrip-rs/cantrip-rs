use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{B}: This creature gets +2/-1 until end of turn."
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{B}"), effects::this_gets::<2, -1>, "{B}: This creature gets +2/-1 until end of turn.")],
    ..oracle::DARKLIT_GARGOYLE
};
