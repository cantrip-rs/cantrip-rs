use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static BACK: CardDef = CardDef {
    abilities: &[ability(cost("{1}"), effects::this_gets::<1, 0>, "{1}: This creature gets +1/+0 until end of turn.")],
    ..oracle::DRONEPACK_KINDRED
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{R}"), effects::this_gets::<1, -1>, "{R}: This creature gets +1/-1 until end of turn."),
        ability(cost("{5}{R}{R}"), effects::transform_self, "{5}{R}{R}: Transform this creature."),
    ],
    back: Some(&BACK),
    ..oracle::VILDIN_PACK_OUTCAST
};
