use cantrip_api::*;
use cantrip_mechanics::{discard_chosen, effects, select, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT};
use cantrip_oracle as oracle;

/// "That player returns a permanent they control to its owner's hand": any one permanent, theirs to choose as the mode resolves.
fn return_a_permanent_they_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::that_player_returns_a_permanent_to_hand(g, item, select::Selection::of(select::exactly(1), &[]).called("permanent"))
}

/// "That player discards a card" (CR 701.9a): the damaged player chooses the card from their hand.
fn discard_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(victim) = item.subject else { return Ok(()) };
    discard_chosen(g, victim, item.object, 1)?;
    Ok(())
}

/// "Whenever this creature deals combat damage to a player, choose one —" (CR 700.2): the controller chooses the mode.
static MODAL: ModalDef = modes(&[
    mode(return_a_permanent_they_control, "That player returns a permanent they control to its owner's hand."),
    mode(discard_a_card, "That player discards a card."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        &MODAL,
        "Whenever this creature deals combat damage to a player, choose one \u{2014} That player returns a permanent they control to its owner's hand; or that player discards a card.",
    )],
    ..oracle::BLIZZARD_SPECTER
};
