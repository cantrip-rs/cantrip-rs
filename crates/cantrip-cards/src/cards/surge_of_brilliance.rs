use cantrip_api::*;
use cantrip_mechanics::{effects, foretell, history};
use cantrip_oracle as oracle;

/// "Paradox \u{2014} Draw a card for each spell you've cast this turn from anywhere other than your hand." The count is read as
/// the spell resolves, the spell itself among the casts counted when it was cast from elsewhere (CR 601.2a, 608.2h).
/// Foretell {1}{U} (CR 702.143a).
fn draw_for_each_spell_cast_from_outside_your_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = history::spells_cast_this_turn_from_outside_your_hand(g, item.controller);
    effects::draw(g, item, n as u32)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], draw_for_each_spell_cast_from_outside_your_hand),
    abilities: &[foretell::ABILITY],
    foretell: Some(mana("{1}{U}")),
    ..oracle::SURGE_OF_BRILLIANCE
};
