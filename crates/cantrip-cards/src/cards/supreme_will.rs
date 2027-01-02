use cantrip_api::*;
use cantrip_mechanics::library::{look_at_top, Rest};
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Look at the top four cards of your library. Put one of them into your hand and the rest on the bottom of your library in any
/// order." (CR 401.4, 701.20e, 609.3)
fn look(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    look_at_top(g, item.controller, item.object, 4, (1, 1), false, |_| true, Rest::BottomChosen)?;
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(effects::counter_first_target_unless_pays::<3>, "Counter target spell unless its controller pays {3}.").targets(&[targets::SPELL]),
    mode(look, "Look at the top four cards of your library. Put one of them into your hand and the rest on the bottom of your library in any order."),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::SUPREME_WILL };
