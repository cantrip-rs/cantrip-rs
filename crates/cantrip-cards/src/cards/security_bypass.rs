use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equipped_creature_cant_be_blocked};
use cantrip_mechanics::{effects, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "As long as enchanted creature is attacking alone, it can't be blocked" (CR 506.5, 509.1b): no "has", so a rule of the Aura's and
/// no ability the creature gains (CR 113.1a). Read as blockers are declared, whether the creature was declared as an attacker or put
/// onto the battlefield attacking.
fn enchanted_creature_cant_be_blocked_while_attacking_alone(q: &dyn Query, source: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    equipped_creature_cant_be_blocked(q, source, blocker, attacker) || !targets::attacking_alone(q, attacker)
}

/// The connive is an ability of the enchanted creature's own (CR 613.1f), so that creature's controller draws and discards, not the
/// Aura's (CR 113.8).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    block_rules: &[enchanted_creature_cant_be_blocked_while_attacking_alone],
    delayed: &[triggered(triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER, effects::this_connives, "Whenever this creature deals combat damage to a player, it connives.")],
    statics: &[static_ability(
        Layer::Ability,
        attached_object,
        statics::grant_delayed_ability,
        "Enchanted creature has \"Whenever this creature deals combat damage to a player, it connives.\"",
    )],
    ..oracle::SECURITY_BYPASS
};
