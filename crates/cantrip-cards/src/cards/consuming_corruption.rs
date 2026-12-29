use cantrip_api::*;
use cantrip_mechanics::{effects, permanents_with_subtype_you_control, targets};
use cantrip_oracle as oracle;

/// "Consuming Corruption deals X damage to target creature or planeswalker and you gain X life, where X is the number of Swamps you
/// control." (CR 120.3, 119.3, 608.2h): X is counted once, as it resolves, over every permanent you control with that land type,
/// basic or not, the word read through this card's text (CR 612.2). An illegal target and the spell does nothing (CR 608.2b).
fn damage_and_gain_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let swamp = g.words(item.object).subtype(Subtype::Swamp);
    let x = permanents_with_subtype_you_control(g, item.controller, swamp) as u32;
    effects::damage_target_and_gain_life(g, item, x, x as i32)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE_OR_PLANESWALKER], damage_and_gain_life), ..oracle::CONSUMING_CORRUPTION };
