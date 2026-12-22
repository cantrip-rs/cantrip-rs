use cantrip_api::*;
use cantrip_mechanics::{effects, permanents_with_subtype_you_control};
use cantrip_oracle as oracle;

/// "Draw a card for each Island you control, then discard two cards." The Islands are counted as the spell resolves: any permanent
/// you control with that land type, basic or not, the type read through this card's own words (CR 612.2).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let island = g.words(item.object).subtype(Subtype::Island);
    let islands = permanents_with_subtype_you_control(g, item.controller, island) as u32;
    effects::player_draws_then_discards(g, item.controller, item.object, islands, 2)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::FLOW_OF_KNOWLEDGE };
