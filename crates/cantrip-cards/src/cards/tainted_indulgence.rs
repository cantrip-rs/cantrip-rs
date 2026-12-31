use std::collections::BTreeSet;

use cantrip_api::*;
use cantrip_mechanics::{discard_chosen, effects};
use cantrip_oracle as oracle;

/// "Draw two cards. Then discard a card unless there are five or more mana values among cards in your graveyard." (CR 121.1,
/// 202.3, 701.9, 608.2c): the different mana values are counted after the draw, this spell still on the stack. A land card's is 0,
/// an {X} is 0 and a split card has the total of its halves, one value.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 2)?;
    g.end_sentence();
    let values: BTreeSet<u32> = g.state().graveyard_cards(item.controller).map(|card| g.mana_value(card)).collect();
    if values.len() < 5 {
        discard_chosen(g, item.controller, item.object, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::TAINTED_INDULGENCE };
