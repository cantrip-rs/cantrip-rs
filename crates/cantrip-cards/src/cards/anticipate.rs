use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

/// "Look at the top three cards of your library. Put one of them into your hand and the rest on the bottom of your library in any
/// order." (CR 401.4)
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top(g, item.controller, item.object, 3, (1, 1), false, |_| true, library::Rest::BottomChosen)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::ANTICIPATE };
