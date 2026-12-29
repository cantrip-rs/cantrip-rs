use cantrip_api::*;
use cantrip_mechanics::{effects, lands, permanents_with_subtype_you_control};
use cantrip_oracle as oracle;

/// "You gain 2 life for each Plains you control" (CR 119.3, 608.2c): the Plains its controller controls as the spell resolves, a
/// Plains under another player's control not counted, the subtype read through the words of this card's text (CR 612.2).
fn gain_2_life_for_each_plains_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let plains = lands::word(g, item.object, lands::sub(Subtype::Plains));
    let plains_you_control = permanents_with_subtype_you_control(g, item.controller, plains) as i32;
    effects::gain_life(g, item, 2 * plains_you_control)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], gain_2_life_for_each_plains_you_control),
    ..oracle::LANDBIND_RITUAL
};
