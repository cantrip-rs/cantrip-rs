use cantrip_api::*;
use cantrip_mechanics::{history, targets};
use cantrip_oracle as oracle;

/// "Draw cards equal to the sacrificed creature's power." (CR 121.1, 608.2h): the power it had as it last existed on the
/// battlefield; 0 or less draws nothing (CR 107.1b).
fn draw_cards_equal_to_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let power = history::sacrificed_creatures_power(g, item.object).max(0);
    g.draw(item.controller, power as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], draw_cards_equal_to_its_power),
    // As an additional cost to cast this spell, sacrifice a creature (CR 118.8).
    additional_cost: Some(Cost::sacrifice(1, targets::filters::creature)),
    ..oracle::LIFES_LEGACY
};
