use cantrip_api::*;
use cantrip_mechanics::{coven, effects, targets, triggers::BEGINNING_OF_YOUR_COMBAT};
use cantrip_oracle as oracle;

/// "Coven \u{2014} At the beginning of combat on your turn, put a +1/+1 counter on up to one target creature you control. Then if you
/// control three or more creatures with different powers, draw a card" (CR 608.2c, 122.1, 207.2c): the draw is judged after the
/// counter, and needs no target.
fn counter_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = targets::object(g, item, 0) {
        g.add_counters(creature, CounterKind::PlusOne, 1);
    }
    g.end_sentence();
    if coven::you_control(g, item.controller) {
        effects::draw_a_card(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        BEGINNING_OF_YOUR_COMBAT,
        counter_then_draw,
        "Coven \u{2014} At the beginning of combat on your turn, put a +1/+1 counter on up to one target creature you control. Then if you control three or more creatures with different powers, draw a card.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL.between(0, 1)])],
    ..oracle::LEINORE_AUTUMN_SOVEREIGN
};
