use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying (This creature can't be blocked except by creatures with flying or reach.)",
    ],
    abilities: &[
        ability(cost("{1}{R}"), effects::damage_first_target::<1>, "{1}{R}: This creature deals 1 damage to any target.").targets(&[targets::ANY]),
    ],
    ..oracle::SHIVAN_HELLKITE
};
