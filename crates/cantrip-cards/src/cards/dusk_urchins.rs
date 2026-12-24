use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::{THIS_ATTACKS_OR_BLOCKS, THIS_DIES}};
use cantrip_oracle as oracle;

/// "When this creature dies, draw a card for each -1/-1 counter on it" (CR 603.10a, 608.2h): the counters it had as it last existed
/// on the battlefield, as one instruction to draw that many (CR 121.2a). None for a creature that had none.
fn draw_a_card_for_each_minus_one_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let counters = g.obj(item.object).counters(CounterKind::MinusOne);
    g.draw(item.controller, counters as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ATTACKS_OR_BLOCKS,
            effects::counters_on_self::<{ CounterKind::MinusOne as usize }, 1>,
            "Whenever this creature attacks or blocks, put a -1/-1 counter on it.",
        ),
        triggered(THIS_DIES, draw_a_card_for_each_minus_one_counter, "When this creature dies, draw a card for each -1/-1 counter on it."),
    ],
    ..oracle::DUSK_URCHINS
};
