use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::{effects, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Enchanted creature has "Whenever this creature deals combat damage to a player, you may draw a card."" (CR 613.1f, 113.10):
/// the creature's ability, so "you" is the creature's controller.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    delayed: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        effects::may_draw_a_card,
        "Whenever this creature deals combat damage to a player, you may draw a card.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        attached_object,
        statics::grant_delayed_ability,
        "Enchanted creature has \"Whenever this creature deals combat damage to a player, you may draw a card.\"",
    )],
    ..oracle::SIXTH_SENSE
};
