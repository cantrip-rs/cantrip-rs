use cantrip_api::*;
use cantrip_mechanics::{effects, suspend, targets};
use cantrip_oracle as oracle;

/// "Return target permanent to its owner's hand. Exile Reality Strobe with three time counters on it." (CR 400.3). An
/// illegal target fizzles the spell (CR 608.2b): nothing is returned and the card is not exiled.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if targets::object(g, item, 0).is_none() {
        return Ok(());
    }
    effects::return_first_target_to_hand(g, item)?;
    g.end_sentence();
    suspend::exile_with_time_counters(g, item.object, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PERMANENT], effect),
    abilities: &[suspend::ability(mana("{2}{U}"), "Suspend 3\u{2014}{2}{U}")],
    suspend: Some(SuspendDef { count: 3, cost: mana("{2}{U}") }),
    ..oracle::REALITY_STROBE
};
