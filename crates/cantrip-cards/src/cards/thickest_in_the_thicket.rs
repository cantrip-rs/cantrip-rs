use cantrip_api::*;
use cantrip_mechanics::{effects, greatest_power, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::plus_one_counters_equal_to_its_power_on_target,
            "When this enchantment enters, put X +1/+1 counters on target creature, where X is that creature's power.",
        )
        .targets(&[targets::CREATURE]),
        triggered(
            triggers::YOUR_END_STEP,
            |g, item| greatest_power::draw_if_you_control_a_greatest_power_creature(g, item, 2),
            "At the beginning of your end step, draw two cards if you control the creature with the greatest power or tied for the greatest power.",
        ),
    ],
    ..oracle::THICKEST_IN_THE_THICKET
};
