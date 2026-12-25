use cantrip_api::*;
use cantrip_mechanics::replacements::PLUS_ONE_COUNTERS_ON_YOUR_CREATURES;
use cantrip_mechanics::{greatest_power, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        |g, item| greatest_power::draw_if_you_control_a_greatest_power_creature(g, item, 1),
        "At the beginning of your end step, draw a card if you control a creature with the greatest power among creatures on the battlefield.",
    )],
    replacements: &[PLUS_ONE_COUNTERS_ON_YOUR_CREATURES],
    ..oracle::HIGH_SCORE
};
