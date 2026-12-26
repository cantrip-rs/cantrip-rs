use cantrip_api::*;
use cantrip_mechanics::{effects, ravenous, targets, triggers};
use cantrip_oracle as oracle;

/// "Heavy Power Hammer \u{2014} Whenever this creature deals combat damage to a player, destroy target artifact or enchantment that
/// player controls." The target is chosen among the damaged player's artifacts and enchantments as the ability goes on the stack
/// (CR 603.3d); with none, the ability is removed from the stack. Trample is printed by the card's keywords.
pub static CARD: CardDef = CardDef {
    enters: Some(ravenous::enters),
    abilities: &[
        ravenous::draw_trigger("When Aberrant enters, if X is 5 or more, draw a card."),
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            effects::destroy_first_target,
            "Heavy Power Hammer \u{2014} Whenever this creature deals combat damage to a player, destroy target artifact or enchantment that player controls.",
        )
        .targets(&[target(targets::artifact_or_enchantment_that_player_controls)]),
    ],
    ..oracle::ABERRANT
};
