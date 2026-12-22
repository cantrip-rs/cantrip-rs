use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
        cost("{R}"),
        effects::this_gets::<1, 0>,
        "{R}: This creature gets +1/+0 until end of turn. Activate no more than twice each turn.",
    ).times_each_turn(2),
    ],
    ..oracle::FIRE_BELLY_CHANGELING
};
