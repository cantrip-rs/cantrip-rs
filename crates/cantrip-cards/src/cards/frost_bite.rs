use cantrip_api::*;
use cantrip_mechanics::{snow, targets};
use cantrip_oracle as oracle;

/// "Frost Bite deals 2 damage to target creature or planeswalker. If you control three or more snow permanents, it deals 3 damage
/// instead." The count is made once, as Frost Bite resolves, from its controller's snow permanents (CR 608.2h, 205.4g). Frost Bite
/// is an instant, not a permanent, so it is not counted.
fn damage_two_or_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let amount = if snow::permanents_you_control(g, item.controller) >= 3 { 3 } else { 2 };
    cantrip_mechanics::damage_target(g, item, 0, amount);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE_OR_PLANESWALKER], damage_two_or_three), ..oracle::FROST_BITE };
