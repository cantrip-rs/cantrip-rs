use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const MILL: Question = Question::new("MillACard", "have the target player mill a card?", "Chosen as Jace's Erasure's ability resolves", "Mill a card", "Don't");

/// "Whenever you draw a card, you may have target player mill a card." (CR 608.2d, 701.17a): one trigger for each card drawn; the
/// target is chosen as the ability goes on the stack, and the mill happens only if the controller says yes as it resolves.
fn may_have_target_player_mill_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&MILL))? {
        effects::target_player_mills::<1>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::YOU_DRAW_A_CARD, may_have_target_player_mill_a_card, "Whenever you draw a card, you may have target player mill a card.")
        .targets(&[targets::PLAYER])],
    ..oracle::JACES_ERASURE
};
