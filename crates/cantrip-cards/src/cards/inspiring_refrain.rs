use cantrip_api::*;
use cantrip_mechanics::{effects, suspend};
use cantrip_oracle as oracle;

/// "Draw two cards. Exile Inspiring Refrain with three time counters on it." The card exiles itself as it resolves, with the
/// three time counters suspend would have put on it (CR 702.62a).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 2)?;
    g.end_sentence();
    suspend::exile_with_time_counters(g, item.object, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    abilities: &[suspend::ability(mana("{2}{U}"), "Suspend 3\u{2014}{2}{U}")],
    suspend: Some(SuspendDef { count: 3, cost: mana("{2}{U}") }),
    ..oracle::INSPIRING_REFRAIN
};
