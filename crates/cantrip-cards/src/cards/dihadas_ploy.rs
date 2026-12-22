use cantrip_api::*;
use cantrip_mechanics::{effects, history, jump_start};
use cantrip_oracle as oracle;

/// "Draw two cards, then discard a card. You gain life equal to the number of cards you've discarded this turn." The count is
/// of the whole turn, the card discarded here and one discarded to jump-start included (CR 608.2h, 701.9).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw_then_discard::<2, 1>(g, item)?;
    let discarded = history::cards_discarded_this_turn(g, item.controller);
    g.gain_life(item.controller, discarded as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    exile_casts: &[jump_start::CAST],
    granted_replacements: &[jump_start::EXILED_AS_IT_LEAVES_THE_STACK],
    ..oracle::DIHADAS_PLOY
};
