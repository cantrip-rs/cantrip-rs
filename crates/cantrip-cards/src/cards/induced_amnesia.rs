use cantrip_api::*;
use cantrip_mechanics::triggers::{THIS_DIES, THIS_ENTERS};
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "When this enchantment enters, target player exiles all cards from their hand face down, then draws that many cards" (CR 406.3,
/// 121.1): every card of the target's hand is exiled face down and remembered as exiled with this enchantment (CR 607.2a), and the
/// same player then draws as many cards as were exiled. Nothing happens if the target has left the game (CR 608.2b).
fn exile_hand_then_draw_that_many(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    let exiled = g.exile_face_down(&hand, Some(g.linked(item)));
    g.end_sentence();
    g.draw(player, exiled.len() as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            exile_hand_then_draw_that_many,
            "When this enchantment enters, target player exiles all cards from their hand face down, then draws that many cards.",
        )
        .targets(&[targets::PLAYER]),
        triggered(
            THIS_DIES,
            effects::return_exiled_to_hand,
            "When this enchantment is put into a graveyard from the battlefield, return the exiled cards to their owner's hand.",
        ),
    ],
    ..oracle::INDUCED_AMNESIA
};
