use cantrip_api::*;
use cantrip_mechanics::{effects::scry_then_reveal_top, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, scry 2, then reveal the top card of your library. If it's a creature card, put it into your hand."
/// (CR 701.22, 701.20a): a creature card revealed goes to the hand; any other card stays on top of the library.
fn scry_two_then_creature_to_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(top) = scry_then_reveal_top::<2>(g, item)? else { return Ok(()) };
    if g.chars(top).is(CardType::Creature) {
        g.return_to_hand_revealed(&[top]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, scry_two_then_creature_to_hand, "When this creature enters, scry 2, then reveal the top card of your library. If it's a creature card, put it into your hand. (To scry 2, look at the top two cards of your library, then put any number of them on the bottom and the rest on top in any order.)")],
    ..oracle::LLANOWAR_EMPATH
};
