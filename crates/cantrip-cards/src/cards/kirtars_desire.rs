use cantrip_api::*;
use cantrip_mechanics::attach::{enchanted_creature_cant_attack, enchanted_creature_cant_block};
use cantrip_mechanics::{targets, threshold};
use cantrip_oracle as oracle;

/// "Threshold — Enchanted creature can't block as long as there are seven or more cards in your graveyard" (CR 207.2c, 509.1b):
/// "your" is the Aura's controller, and the count is asked as blockers are declared.
fn enchanted_creature_cant_block_with_threshold(q: &dyn Query, source: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    enchanted_creature_cant_block(q, source, blocker, attacker) || !threshold(q, q.controller(source))
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    attack_rules: &[enchanted_creature_cant_attack],
    block_rules: &[enchanted_creature_cant_block_with_threshold],
    ..oracle::KIRTARS_DESIRE
};
