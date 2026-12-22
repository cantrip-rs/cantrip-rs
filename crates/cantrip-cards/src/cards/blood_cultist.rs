use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::damage_first_target::<1>, "{T}: This creature deals 1 damage to target creature.")
            .targets(&[targets::CREATURE]),
        triggered(
            triggers::CREATURE_DEALT_DAMAGE_BY_THIS_DIES,
            effects::plus_one_counter_on_this,
            "Whenever a creature dealt damage by this creature this turn dies, put a +1/+1 counter on this creature.",
        ),
    ],
    ..oracle::BLOOD_CULTIST
};
