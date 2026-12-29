use cantrip_api::*;
use cantrip_mechanics::library::{look_at_top_select, Rest};
use cantrip_mechanics::{counter_unless_pays_x, select, targets};
use cantrip_oracle as oracle;

/// "Look at the top X cards of your library. Put up to two of them into your hand and the rest on the bottom of your library in a
/// random order." (CR 107.3a, 401.4, 701.20e)
fn look(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::cards(select::up_to(2));
    look_at_top_select(g, item.controller, item.object, item.x as usize, rule, false, Rest::BottomRandom)?;
    Ok(())
}

/// "Counter target spell unless its controller pays twice {X}." (CR 118.12a, 107.3c): one payment of the {X} at twice X, asked even
/// when that is 0 (CR 118.5).
fn counter_unless_twice_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    counter_unless_pays_x(g, item, 0, 2 * item.x)?;
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(look, "Look at the top X cards of your library. Put up to two of them into your hand and the rest on the bottom of your library in a random order."),
    mode(counter_unless_twice_x, "Counter target spell unless its controller pays twice {X}.").targets(&[targets::SPELL]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::THASSAS_INTERVENTION };
