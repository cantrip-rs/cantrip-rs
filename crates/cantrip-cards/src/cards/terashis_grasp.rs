use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target artifact or enchantment. You gain life equal to its mana value." (CR 115.1, 701.8a, 119.3). The mana value is read
/// while the permanent is still the target; if it is an indestructible permanent it is not destroyed, and the life is still gained.
/// A target that is gone when this resolves makes the whole spell do nothing (CR 608.2b), so no life is gained.
fn destroy_and_gain_life_equal_to_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let mana_value = g.mana_value(permanent);
    effects::destroy_first_target(g, item)?;
    g.end_sentence();
    g.gain_life(item.controller, mana_value as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_OR_ENCHANTMENT], destroy_and_gain_life_equal_to_mana_value),
    ..oracle::TERASHIS_GRASP
};
