use cantrip_api::*;
use cantrip_mechanics::{delayed, triggers::THIS_ATTACKS_OR_BLOCKS};
use cantrip_oracle as oracle;

/// "Put a -1/-1 counter on it at end of combat" (CR 603.7c): nothing once it has left the battlefield, as it is
/// another object then (CR 400.7).
fn minus_one_counter_at_end_of_combat(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(it) = item.subject {
        g.add_counters(it, CounterKind::MinusOne, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS_OR_BLOCKS,
        delayed::at_end_of_combat_about_this,
        "Whenever this creature attacks or blocks, put a -1/-1 counter on it at end of combat.",
    )],
    delayed: &[delayed_trigger(
        minus_one_counter_at_end_of_combat,
        "Whenever this creature attacks or blocks, put a -1/-1 counter on it at end of combat.",
    )],
    ..oracle::WICKER_WARCRAWLER
};
