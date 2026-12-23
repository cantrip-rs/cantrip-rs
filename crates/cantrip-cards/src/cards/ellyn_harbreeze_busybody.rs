use cantrip_api::*;
use cantrip_mechanics::history;
use cantrip_mechanics::library::{look_at_top, Rest};
use cantrip_oracle as oracle;

// "Choose a Background" (CR 702.124k) does nothing in play: the deck rules read it from the Oracle text, as for Gut, True Soul Zealot.

/// Look at the top X cards of your library, where X is the number of tokens you created this turn as this resolves (the
/// tokens counted are those created before the ability resolves, whether or not they are still there: a ruling of
/// 2022-06-10). Put one of those cards into your hand and the rest on the bottom of your library in a random order. No
/// tokens is looking at nothing, which does nothing.
fn look(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = item.controller;
    let tokens = history::tokens_created_this_turn(g, player);
    look_at_top(g, player, item.object, tokens, (1, 1), false, |_| true, Rest::BottomRandom)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        look,
        "{T}: Look at the top X cards of your library, where X is the number of tokens you created this turn. Put one of those cards into your hand and the rest on the bottom of your library in a random order.",
    )],
    ..oracle::ELLYN_HARBREEZE_BUSYBODY
};
