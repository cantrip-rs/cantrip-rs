use cantrip_api::*;
use cantrip_mechanics::library::{look_at_top, Rest};
use cantrip_oracle as oracle;

/// "Look at the top three cards of your library. Put one of them into your hand and the rest on the bottom of your
/// library in any order. Proliferate." (CR 701.34a.) A library shorter than three shows what it has (CR 609.3).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = item.controller;
    look_at_top(g, player, item.object, 3, (1, 1), false, |_| true, Rest::BottomChosen)?;
    g.proliferate(player, item.object)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::EXPERIMENTAL_AUGURY };
