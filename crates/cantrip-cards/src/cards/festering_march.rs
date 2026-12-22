use cantrip_api::*;
use cantrip_mechanics::{effects, suspend};
use cantrip_oracle as oracle;

/// "Creatures your opponents control get -1/-1 until end of turn. Exile Festering March with three time counters on it." (CR
/// 611.2c, 607.2a). The -1/-1 applies to the creatures your opponents control as it resolves, and a creature with toughness 0
/// or less dies as a state-based action (CR 704.5f). The exile is the card's last instruction (CR 608.2c).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::creatures_your_opponents_control_get::<-1, -1>(g, item)?;
    g.end_sentence();
    suspend::exile_with_time_counters(g, item.object, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    abilities: &[suspend::ability(mana("{2}{B}"), "Suspend 3\u{2014}{2}{B}")],
    suspend: Some(SuspendDef { count: 3, cost: mana("{2}{B}") }),
    ..oracle::FESTERING_MARCH
};
