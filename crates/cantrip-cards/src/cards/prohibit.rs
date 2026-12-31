use cantrip_api::*;
use cantrip_mechanics::{counter_target, targets};
use cantrip_oracle as oracle;

/// "Counter target spell if its mana value is 2 or less. If this spell was kicked, counter that spell if its mana value is 4 or
/// less instead." (CR 702.33, 701.6a): any spell is a legal target, kicked or not, and its mana value is asked as this resolves
/// (CR 608.2c), an {X} on the stack counting what was chosen (CR 202.3e).
fn counter_by_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let limit = if item.kicked > 0 { 4 } else { 2 };
    if targets::object(g, item, 0).is_some_and(|spell| g.mana_value(spell) <= limit) {
        counter_target(g, item, 0);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{2}")),
    spell: spell(&[targets::SPELL], counter_by_mana_value),
    ..oracle::PROHIBIT
};
