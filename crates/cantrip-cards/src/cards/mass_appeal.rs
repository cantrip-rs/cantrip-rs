use cantrip_api::*;
use cantrip_mechanics::{effects, permanents_with_subtype_you_control};
use cantrip_oracle as oracle;

/// "Draw a card for each Human you control." (CR 121.2, 608.2h): the Humans its controller controls as the spell resolves, creatures or not;
/// "Human" is read through this spell's own words (CR 612.2).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let human = g.words(item.object).subtype(Subtype::Human);
    let humans = permanents_with_subtype_you_control(g, item.controller, human) as u32;
    effects::draw(g, item, humans)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::MASS_APPEAL };
