use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target enchantment that player controls": an enchantment under the control of the damaged player, the trigger's subject
/// (CR 115.1, 603.3d). Artifact-or-enchantment's own check does the control part; this keeps the enchantments.
fn enchantment_that_player_controls(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let Target::Object(id) = t else { return false };
    q.chars(id).is(CardType::Enchantment) && targets::artifact_or_enchantment_that_player_controls(q, asker, t)
}

/// "Whenever this creature deals damage to a player, destroy target enchantment that player controls" (CR 701.8, 603.2, 120.2):
/// any damage, combat or not, the trigger's subject is the damaged player; with no such enchantment the ability is removed (CR 603.3d).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::DAMAGE, triggers::this_deals_damage_to_a_player),
        effects::destroy_first_target,
        "Whenever this creature deals damage to a player, destroy target enchantment that player controls.",
    )
    .targets(&[target(enchantment_that_player_controls)])],
    ..oracle::SOLTARI_VISIONARY
};
