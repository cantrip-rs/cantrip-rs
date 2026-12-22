use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{3}{R}"), effects::damage_first_target::<1>, "{3}{R}: This creature deals 1 damage to any target.").targets(&[targets::ANY]),
    ],
    ..oracle::FLAMEKIN_SPITFIRE
};
