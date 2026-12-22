use cantrip_api::*;
use cantrip_mechanics::{counter_target, mana_value_x, targets};
use cantrip_oracle as oracle;

/// "Counter target spell if its mana value is X" (CR 202.3e, 608.2c): any spell may be the target, and its mana value is asked as
/// this resolves; of another mana value, nothing happens to it.
fn counter_if_its_mana_value_is_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if targets::object(g, item, 0).is_some_and(|spell| g.mana_value(spell) == item.x) {
        counter_target(g, item, 0);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[mana_value_x::shoal::<{ Color::Blue as u8 }>("Exile a blue card with mana value X from your hand")],
    spell: spell(&[targets::SPELL], counter_if_its_mana_value_is_x),
    ..oracle::DISRUPTING_SHOAL
};
