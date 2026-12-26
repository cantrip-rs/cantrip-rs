use cantrip_api::*;
use cantrip_mechanics::{destroy_target_no_regen, targets};
use cantrip_oracle as oracle;

/// Target artifact or enchantment with mana value X (CR 115.1, 107.3a).
fn artifact_or_enchantment_with_mana_value_x(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if (targets::ARTIFACT_OR_ENCHANTMENT.filter)(q, asker, t) && targets::mana_value_is_x(q, id))
}

/// "Destroy target artifact or enchantment with mana value X. It can't be regenerated. You gain X life" (CR 701.19c, 119.3):
/// the life is gained once the destruction has been tried, if the target was still legal (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(_) = destroy_target_no_regen(g, item, 0) else { return Ok(()) };
    g.gain_life(item.controller, item.x as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(artifact_or_enchantment_with_mana_value_x)], effect),
    late_targets: true,
    ..oracle::MOLDER
};
