use cantrip_api::*;
use cantrip_mechanics::{damage_target, targets};
use cantrip_oracle as oracle;

/// "Voltage Surge deals 2 damage to target creature or planeswalker. If this spell's additional cost was paid, Voltage Surge
/// deals 4 damage instead." A copy of the spell has the cost paid when the original did (CR 707.10).
fn surge(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_target(g, item, 0, if item.paid > 0 { 4 } else { 2 });
    Ok(())
}

/// "As an additional cost to cast this spell, you may sacrifice an artifact" (CR 601.2b): announced before the target.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_OR_PLANESWALKER], surge),
    late_targets: true,
    optional_cost: Some(OptionalCost::new(sacrifice(1, targets::filters::artifact))),
    labels: &["Cast without sacrificing", "Sacrifice an artifact"],
    ..oracle::VOLTAGE_SURGE
};
