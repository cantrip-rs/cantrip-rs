use cantrip_api::*;
use cantrip_mechanics::{effects, fight, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{R}").and(TAP), fight::this_and_first_target_bite_each_other, "{R}, {T}: This creature deals damage equal to its power to target creature. That creature deals damage equal to its power to this creature.")
            .targets(&[targets::CREATURE]),
        triggered(
            triggers::CREATURE_DEALT_DAMAGE_BY_THIS_DIES,
            effects::plus_one_counter_on_this,
            "Whenever a creature dealt damage by this creature this turn dies, put a +1/+1 counter on this creature.",
        ),
    ],
    ..oracle::VEIN_DRINKER
};
