use cantrip_api::*;
use cantrip_mechanics::{card_types_in_graveyard, effects};
use cantrip_oracle as oracle;

/// "Draw X cards, where X is the number of card types among cards in your graveyard." (CR 121.1, 205.2a): X is counted as the spell
/// resolves.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = card_types_in_graveyard(g, item.controller) as u32;
    effects::draw(g, item, x)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::LUCID_DREAMS };
