use cantrip_api::*;
use cantrip_mechanics::triggers::{AN_OPPONENT_SEARCHES_THEIR_LIBRARY, THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Put X +1/+1 counters on him. Then draw half X cards, rounded down." X is the one the spell was cast with
/// (CR 107.3m), which the permanent keeps. The counters go on first (CR 608.2c) and only on him if he is still there;
/// the draw happens either way.
fn enters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.obj(item.object).x as i32;
    if x > 0 && g.is_on_battlefield(item.object) {
        g.add_counters(item.object, CounterKind::PlusOne,(x) as i32);
    }
    if x / 2 > 0 {
        g.draw(item.controller, (x / 2) as u32);
    }
    Ok(())
}

fn grow_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::PlusOne, 1);
    g.draw(item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, enters, "When Wan Shi Tong enters, put X +1/+1 counters on him. Then draw half X cards, rounded down."),
        triggered(AN_OPPONENT_SEARCHES_THEIR_LIBRARY, grow_and_draw, "Whenever an opponent searches their library, put a +1/+1 counter on Wan Shi Tong and draw a card."),
    ],
    ..oracle::WAN_SHI_TONG_LIBRARIAN
};
