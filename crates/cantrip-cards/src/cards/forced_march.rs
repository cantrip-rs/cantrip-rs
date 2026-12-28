use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Destroy all creatures with mana value X or less" (CR 701.8a, 107.3a): X is the value paid for {X} as the spell was cast, and every
/// creature on the battlefield with mana value X or less, whoever controls it, is destroyed at once.
fn destroy_all_creatures_with_mana_value_x_or_less(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_creatures_with_mana_value_between(g, 0, u32::from(item.x));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], destroy_all_creatures_with_mana_value_x_or_less),
    ..oracle::FORCED_MARCH
};
