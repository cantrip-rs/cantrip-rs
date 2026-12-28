use cantrip_api::*;
use cantrip_mechanics::{effects, permanents_with_subtype_you_control};
use cantrip_oracle as oracle;

/// "Draw a card for each Spirit you control." (CR 121.2, 608.2h): the Spirits its controller controls as the spell resolves, creatures or not;
/// "Spirit" is read through this spell's own words (CR 612.2).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let spirit = g.words(item.object).subtype(Subtype::Spirit);
    let spirits = permanents_with_subtype_you_control(g, item.controller, spirit) as u32;
    effects::draw(g, item, spirits)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::RIBBONS_OF_THE_REIKAI };
