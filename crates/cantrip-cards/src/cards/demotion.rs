use cantrip_api::*;
use cantrip_mechanics::{attach, targets};
use cantrip_oracle as oracle;

/// "Enchanted creature can't block, and its activated abilities can't be activated." (CR 509.1b, 602.5): rules of the Aura's,
/// mana and loyalty abilities included, triggered abilities untouched.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    block_rules: &[attach::enchanted_creature_cant_block],
    activation_rules: &[attach::enchanted_permanent_cant_activate],
    ..oracle::DEMOTION
};
