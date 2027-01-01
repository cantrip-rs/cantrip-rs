use cantrip_api::*;
use cantrip_mechanics::{fight, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_OR_PLANESWALKER.counted()], fight::first_target_deals_its_power_to_each_other_target),
    ..oracle::SPINNING_WHEEL_KICK
};
