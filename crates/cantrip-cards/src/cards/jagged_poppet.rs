use cantrip_api::*;
use cantrip_mechanics::{discard_chosen, that_player_discards_that_many, triggers, you_have_no_cards_in_hand};
use cantrip_oracle as oracle;

/// "Whenever this creature is dealt damage, discard that many cards" (CR 701.9a): its controller discards as many cards as the
/// damage dealt to it, chosen by that player.
fn you_discard_that_many(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    discard_chosen(g, item.controller, item.object, item.matched_damage_amount())?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_DEALT_DAMAGE, you_discard_that_many, "Whenever this creature is dealt damage, discard that many cards.")
            .damage_amount(),
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            that_player_discards_that_many,
            "Hellbent \u{2014} Whenever this creature deals combat damage to a player, if you have no cards in hand, that player discards cards equal to the damage.",
        )
        .damage_amount()
        .condition(you_have_no_cards_in_hand),
    ],
    ..oracle::JAGGED_POPPET
};
