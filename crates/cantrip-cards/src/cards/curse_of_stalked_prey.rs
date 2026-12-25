use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_DEALS_COMBAT_DAMAGE_TO_ENCHANTED_PLAYER,
        effects::plus_one_counter_on_that_permanent,
        "Whenever a creature deals combat damage to enchanted player, put a +1/+1 counter on that creature.",
    )],
    enchant: Some(targets::PLAYER),
    ..oracle::CURSE_OF_STALKED_PREY
};
