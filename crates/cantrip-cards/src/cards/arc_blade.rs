use cantrip_api::*;
use cantrip_mechanics::{effects, suspend, targets};
use cantrip_oracle as oracle;

/// "Arc Blade deals 2 damage to any target. Exile Arc Blade with three time counters on it." (CR 120.3). The card exiles
/// itself as it resolves, with the three time counters suspend would have put on it (CR 702.62a).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_first_target::<2>(g, item)?;
    g.end_sentence();
    suspend::exile_with_time_counters(g, item.object, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], effect),
    abilities: &[suspend::ability(mana("{2}{R}"), "Suspend 3\u{2014}{2}{R}")],
    suspend: Some(SuspendDef { count: 3, cost: mana("{2}{R}") }),
    ..oracle::ARC_BLADE
};
