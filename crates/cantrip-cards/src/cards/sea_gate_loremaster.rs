use cantrip_api::*;
use cantrip_mechanics::{effects, permanents_with_subtype_you_control};
use cantrip_oracle as oracle;

/// "Draw a card for each Ally you control." (CR 121.2, 608.2h): counted as the ability resolves, so the Loremaster, itself an Ally, counts
/// while it is still on the battlefield; "Ally" is read through the words of its text (CR 612.2).
fn draw_for_each_ally(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let ally = g.words(item.object).subtype(Subtype::Ally);
    let allies = permanents_with_subtype_you_control(g, item.controller, ally) as u32;
    effects::draw(g, item, allies)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, draw_for_each_ally, "{T}: Draw a card for each Ally you control.")],
    ..oracle::SEA_GATE_LOREMASTER
};
