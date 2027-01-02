use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::CREATURE_DEALT_DAMAGE_BY_THIS_DIES,
            effects::plus_one_counter_on_this,
            "Whenever a creature dealt damage by this creature this turn dies, put a +1/+1 counter on this creature.",
        ),
        ability(cost("{1}{R}"), effects::damage_first_target::<1>, "{1}{R}: This creature deals 1 damage to target creature.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::VAMPIRIC_DRAGON
};
