use cantrip_api::*;
use cantrip_mechanics::{effects, permanents_with_subtype_you_control};
use cantrip_oracle as oracle;

/// "Draw a card for each Island you control." (CR 121.2, 608.2h): the Islands its controller controls as the spell resolves, basic or not;
/// "Island" is read through this spell's own words (CR 612.2).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let island = g.words(item.object).subtype(Subtype::Island);
    let islands = permanents_with_subtype_you_control(g, item.controller, island) as u32;
    effects::draw(g, item, islands)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::FLOW_OF_IDEAS };
