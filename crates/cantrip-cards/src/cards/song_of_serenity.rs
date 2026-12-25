use cantrip_api::*;
use cantrip_mechanics::targets::is_enchanted;
use cantrip_oracle as oracle;

/// "Creatures that are enchanted can't attack" (CR 508.1c, 303.4b): a creature with an Aura attached to it, whoever controls the
/// Aura, may not be declared an attacker. A creature already attacking stays so if it becomes enchanted afterwards (CR 506.4a).
fn creature_that_is_enchanted_cant_attack(q: &dyn Query, _: &Asker, attacker: ObjectId, _: Target) -> bool {
    !is_enchanted(q, attacker)
}

/// "Creatures that are enchanted can't block" (CR 509.1b): an enchanted creature may not block.
fn creature_that_is_enchanted_cant_block(q: &dyn Query, _: ObjectId, blocker: ObjectId, _: ObjectId) -> bool {
    !is_enchanted(q, blocker)
}

pub static CARD: CardDef = CardDef {
    attack_rules: &[creature_that_is_enchanted_cant_attack],
    block_rules: &[creature_that_is_enchanted_cant_block],
    ..oracle::SONG_OF_SERENITY
};
