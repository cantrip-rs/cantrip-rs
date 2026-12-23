use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{G}{G}"),
        effects::this_gets_plus_x_x_for_this_power,
        "{2}{G}{G}: This creature gets +X/+X until end of turn, where X is its power.",
    )],
    ..oracle::YEW_SPIRIT
};
