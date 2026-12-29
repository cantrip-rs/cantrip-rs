use cantrip_api::*;
use cantrip_mechanics::{devotion::devotion, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, put a number of +1/+1 counters on it equal to your devotion to green." Devotion (CR 700.5) is
/// counted as the ability resolves (this creature itself counts while it is on the battlefield), green read through the words
/// of this card's text (CR 612).
fn put_counters_equal_to_devotion_to_green(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let color = g.words(item.object).color(Color::Green);
    let n = devotion(g, item.controller, color);
    g.add_counters(item.object, CounterKind::PlusOne, n as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        put_counters_equal_to_devotion_to_green,
        "When this creature enters, put a number of +1/+1 counters on it equal to your devotion to green.",
    )],
    ..oracle::REVERENT_HUNTER
};
