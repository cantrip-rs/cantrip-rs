use cantrip_api::*;
use cantrip_mechanics::{effects, targets::filters};
use cantrip_oracle as oracle;

/// "You gain life equal to the sacrificed enchantment's mana value" (CR 202.3, 608.2h): as it last existed on the battlefield.
fn gain_life_equal_sacrificed_enchantments_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(&enchantment) = g.cost_objects(item).first() else { return Ok(()) };
    let mana_value = g.mana_value(enchantment) as i32;
    effects::gain_life(g, item, mana_value)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        sacrifice(1, filters::enchantment),
        gain_life_equal_sacrificed_enchantments_mana_value,
        "Sacrifice an enchantment: You gain life equal to the sacrificed enchantment's mana value.",
    )],
    ..oracle::FAITH_HEALER
};
