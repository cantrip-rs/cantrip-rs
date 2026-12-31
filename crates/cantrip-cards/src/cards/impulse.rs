use cantrip_api::*;
use cantrip_mechanics::library::{look_at_top, Rest};
use cantrip_oracle as oracle;

/// "Look at the top four cards of your library. Put one of them into your hand and the rest on the bottom of your library in any
/// order." (CR 701.20e, 608.2d, 609.3): one card must be taken, and a library with fewer shows what it has. It is not a draw
/// (the ruling).
fn impulse(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    look_at_top(g, item.controller, item.object, 4, (1, 1), false, |_| true, Rest::BottomChosen)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], impulse), ..oracle::IMPULSE };
