use cantrip_api::*;
use cantrip_mechanics::{targets, umbra_armor};
use cantrip_oracle as oracle;

/// "As long as another player controls enchanted creature" (CR 109.5): whether `creature` is the one this Aura is attached to and its
/// controller is not the Aura's.
fn enchanted_and_another_players(q: &dyn Query, aura: ObjectId, creature: ObjectId) -> bool {
    q.attached_to(aura) == Some(creature) && q.controller(creature) != q.controller(aura)
}

fn it_cant_attack(q: &dyn Query, asker: &Asker, attacker: ObjectId, _: Target) -> bool {
    !enchanted_and_another_players(q, asker.source, attacker)
}

fn it_cant_block(q: &dyn Query, source: ObjectId, blocker: ObjectId, _: ObjectId) -> bool {
    !enchanted_and_another_players(q, source, blocker)
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    attack_rules: &[it_cant_attack],
    block_rules: &[it_cant_block],
    replacements: &[umbra_armor::UMBRA_ARMOR_ON_YOUR_CREATURE],
    ..oracle::DOG_UMBRA
};
