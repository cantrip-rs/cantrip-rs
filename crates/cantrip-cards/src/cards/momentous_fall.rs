use cantrip_api::*;
use cantrip_mechanics::{history, targets};
use cantrip_oracle as oracle;

/// "You draw cards equal to the sacrificed creature's power, then you gain life equal to its toughness." (CR 121.1, 119.3,
/// 608.2h): both as the creature last existed on the battlefield (the ruling, 2010-06-15); 0 or less is none (CR 107.1b).
fn draw_its_power_then_gain_its_toughness(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let power = history::sacrificed_creatures_power(g, item.object).max(0);
    let toughness = history::sacrificed_creatures_toughness(g, item.object).max(0);
    g.draw(item.controller, power as u32);
    g.end_sentence();
    g.gain_life(item.controller, toughness);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], draw_its_power_then_gain_its_toughness),
    // As an additional cost to cast this spell, sacrifice a creature (CR 118.8).
    additional_cost: Some(Cost::sacrifice(1, targets::filters::creature)),
    ..oracle::MOMENTOUS_FALL
};
