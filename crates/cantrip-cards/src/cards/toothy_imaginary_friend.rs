use cantrip_api::*;
use cantrip_mechanics::triggers::{THIS_LEAVES, YOU_DRAW_A_CARD};
use cantrip_mechanics::{effects, partner_with};
use cantrip_oracle as oracle;

/// "When Toothy leaves the battlefield, draw a card for each +1/+1 counter on it" (CR 603.10a, 608.2h): the counters it had as it
/// last existed on the battlefield, drawn one at a time (CR 121.2).
fn draw_a_card_for_each_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let counters = g.obj(item.object).counters(CounterKind::PlusOne);
    g.draw(item.controller, counters as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!(
            "Pir, Imaginative Rascal",
            "Partner with Pir, Imaginative Rascal (When this creature enters, target player may put Pir into their hand from their library, then shuffle.)"
        ),
        // "Whenever you draw a card, put a +1/+1 counter on Toothy." (CR 121.2, 122.1): one counter for each draw by its controller.
        triggered(YOU_DRAW_A_CARD, effects::plus_one_counter_on_this, "Whenever you draw a card, put a +1/+1 counter on Toothy."),
        triggered(THIS_LEAVES, draw_a_card_for_each_counter, "When Toothy leaves the battlefield, draw a card for each +1/+1 counter on it."),
    ],
    ..oracle::TOOTHY_IMAGINARY_FRIEND
};
