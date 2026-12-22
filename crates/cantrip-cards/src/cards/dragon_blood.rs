use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{3}, {T}"), effects::plus_one_counters_on_target::<1>, "{3}, {T}: Put a +1/+1 counter on target creature.").targets(&[targets::CREATURE]),
    ],
    ..oracle::DRAGON_BLOOD
};
