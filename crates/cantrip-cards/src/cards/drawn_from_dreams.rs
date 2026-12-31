use cantrip_api::*;
use cantrip_mechanics::library::{self, Rest};
use cantrip_oracle as oracle;

/// "Look at the top seven cards of your library. Put two of them into your hand and the rest on the bottom of your library in a
/// random order." (CR 701.20e). A library of fewer than seven shows what it has (CR 609.3), and the two shrink with it.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top(g, item.controller, item.object, 7, (2, 2), false, |_| true, Rest::BottomRandom)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::DRAWN_FROM_DREAMS };
