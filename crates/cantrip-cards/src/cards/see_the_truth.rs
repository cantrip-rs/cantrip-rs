use cantrip_api::*;
use cantrip_mechanics::cast_from_outside_your_hand;
use cantrip_mechanics::library::{look_at_top, Rest};
use cantrip_oracle as oracle;

/// "Look at the top three cards of your library. Put one of those cards into your hand and the rest on the bottom of your
/// library in any order. If this spell was cast from anywhere other than your hand, put each of those cards into your hand
/// instead." (CR 601.2a, 608.2c, 707.10): a copy was not cast, so it takes one (the ruling); a library of fewer cards shows
/// what it has (CR 609.3).
fn see_the_truth(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let taken = if cast_from_outside_your_hand(g, item.object, item.controller) { 3 } else { 1 };
    look_at_top(g, item.controller, item.object, 3, (taken, taken), false, |_| true, Rest::BottomChosen)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], see_the_truth), ..oracle::SEE_THE_TRUTH };
