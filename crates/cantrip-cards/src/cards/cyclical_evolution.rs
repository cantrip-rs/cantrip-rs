use cantrip_api::*;
use cantrip_mechanics::{effects, suspend, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +3/+3 until end of turn. Exile Cyclical Evolution with three time counters on it." The card exiles
/// itself as it resolves, with the three time counters suspend would have put on it (CR 702.62a).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets::<3, 3>(g, item)?;
    g.end_sentence();
    suspend::exile_with_time_counters(g, item.object, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effect),
    abilities: &[suspend::ability(mana("{2}{G}"), "Suspend 3\u{2014}{2}{G}")],
    suspend: Some(SuspendDef { count: 3, cost: mana("{2}{G}") }),
    ..oracle::CYCLICAL_EVOLUTION
};
