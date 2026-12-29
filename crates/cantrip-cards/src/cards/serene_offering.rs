use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target enchantment. You gain life equal to its mana value." (CR 701.8a, 119.3, 202.3): the mana value is read before the
/// enchantment is destroyed, and the life is gained after.
fn destroy_target_enchantment_gain_life_equal_to_its_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(enchantment) = targets::object(g, item, 0) else { return Ok(()) };
    let life = g.mana_value(enchantment) as i32;
    effects::destroy_first_target(g, item)?;
    g.end_sentence();
    g.gain_life(item.controller, life);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ENCHANTMENT], destroy_target_enchantment_gain_life_equal_to_its_mana_value),
    ..oracle::SERENE_OFFERING
};
