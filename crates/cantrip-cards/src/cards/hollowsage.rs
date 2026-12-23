use cantrip_api::*;
use cantrip_mechanics::{discard_chosen, effects, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("HollowsageDiscard", "have target player discard a card?", "", "Discard", "Don't").no_default();

/// "Whenever this creature becomes untapped, you may have target player discard a card." (CR 603.5, 701.9a, 701.26b): the target
/// is chosen as the trigger goes on the stack, and as it resolves the controller decides whether that player discards. The target
/// player chooses the card (CR 701.9b). A target that has become illegal does nothing (CR 608.2b).
fn you_may_have_target_player_discard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        discard_chosen(g, player, item.object, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_BECOMES_UNTAPPED,
        you_may_have_target_player_discard,
        "Whenever this creature becomes untapped, you may have target player discard a card.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::HOLLOWSAGE
};
