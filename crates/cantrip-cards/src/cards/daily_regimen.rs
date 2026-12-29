use cantrip_api::*;
use cantrip_mechanics::{attach, targets};
use cantrip_oracle as oracle;

/// "{1}{W}: Put a +1/+1 counter on enchanted creature." (CR 602.1, 122.1a, 303.4m): an Aura's ability on the creature it enchants.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[ability(cost("{1}{W}"), attach::plus_one_counter_on_enchanted_creature, "{1}{W}: Put a +1/+1 counter on enchanted creature.")],
    ..oracle::DAILY_REGIMEN
};
