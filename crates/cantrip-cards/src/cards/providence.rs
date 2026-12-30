use cantrip_api::*;
use cantrip_mechanics::opening_hand;
use cantrip_oracle as oracle;

/// "Your life total becomes 26." (CR 119.5): the difference is gained or lost. The spell, and the delayed ability each revealed
/// copy sets up at the first upkeep (CR 103.6b).
fn life_becomes_26(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.set_life_total(item.controller, 26);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    opening_reveal: Some(opening_hand::at_the_first_upkeep),
    spell: spell(&[], life_becomes_26),
    delayed: &[delayed_trigger(life_becomes_26, "at the beginning of the first upkeep, your life total becomes 26.")],
    ..oracle::PROVIDENCE
};
