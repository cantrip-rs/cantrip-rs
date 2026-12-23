use cantrip_api::*;
use cantrip_mechanics::{effects, graveyards, targets, triggers};
use cantrip_oracle as oracle;

const EXILE_IT: Question = Question::new("Exile", "exile the targeted card?", "", "Exile it", "Leave it");
const RETURN_IT: Question = Question::new("ReturnToHand", "pay 3 life to return {subject} to your hand?", "It is in your graveyard", "Pay 3 life", "Leave it");

/// "You may exile target card from a graveyard" (CR 608.2b, 608.2d): the target is chosen as the ability goes on the stack, and
/// whether to exile it as the ability resolves, if it is still there.
fn may_exile_target_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&EXILE_IT))? {
        g.exile(card);
    }
    Ok(())
}

/// "You may pay 3 life. If you do, return this card to your hand." Only a player with 3 life or more is asked (CR 119.4).
fn pay_to_return(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let card = item.object;
    if g.may_pay(g.item_asker(item, item.controller), card, life(3), &RETURN_IT)? {
        g.return_to_hand(&[card]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, may_exile_target_card, "When this creature enters, you may exile target card from a graveyard.")
            .targets(&[targets::CARD_IN_A_GRAVEYARD]),
        // The surveil is over before the ability triggers (CR 701.25d), so the surveil that put this card there counts.
        triggered(
            triggers::YOU_SURVEIL,
            pay_to_return,
            "Whenever you surveil, if this card is in your graveyard, you may pay 3 life. If you do, return this card to your hand.",
        )
        .condition(graveyards::this_card_is_in_your_graveyard)
        .functions_in(IN_A_GRAVEYARD),
    ],
    ..oracle::BLOOD_OPERATIVE
};
