use cantrip_api::*;
use cantrip_mechanics::{discard_chosen, targets};
use cantrip_oracle as oracle;

static PAY: Question = Question::new("Pay", "sacrifice {cost}?", "If you don't, discard a card", "Sacrifice a permanent", "Discard a card").no_default();

/// "Draw X cards. For each card drawn this way, discard a card unless you sacrifice a permanent." X is the one the spell was cast
/// with (CR 107.3a). "You draw the cards, then sacrifice any permanents you want to sacrifice, then discard the required number of
/// card from your hand" (2004-10-04 ruling): once for each card really drawn, a card drawn in place of another included and a
/// replaced draw left out (CR 614.6), the player may sacrifice a permanent (CR 118.12a, 701.21a), and then they discard a card for
/// each one they didn't pay for, together (CR 701.9a). With no permanent to sacrifice the player is not asked.
fn draw_x_then_discard_or_sacrifice_for_each(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let before = g.history().drawn(you);
    g.draw(you, item.x);
    let mut discards = 0;
    for _ in before..g.history().drawn(you) {
        if !g.may_pay(g.item_asker(item, you), item.object, Cost::sacrifice(1, targets::filters::any), &PAY)? {
            discards += 1;
        }
    }
    discard_chosen(g, you, item.object, discards)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], draw_x_then_discard_or_sacrifice_for_each), ..oracle::READ_THE_RUNES };
