use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{R}"), effects::creatures_you_control_get::<1, 0>, "{R}: Each creature you control gets +1/+0 until end of turn.")],
    ..oracle::MOONVEIL_DRAGON
};
