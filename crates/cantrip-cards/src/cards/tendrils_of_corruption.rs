use cantrip_api::*;
use cantrip_mechanics::{effects, permanents_with_subtype_you_control, targets};
use cantrip_oracle as oracle;

/// "Tendrils of Corruption deals X damage to target creature and you gain X life, where X is the number of Swamps you
/// control." (CR 120.3, 119.3, 608.2h): counted once, as it resolves, any permanent with the land type, the word read
/// through the spell's text (CR 612.2). An illegal target and the spell doesn't resolve (CR 608.2b).
fn drain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let swamp = g.words(item.object).subtype(Subtype::Swamp);
    let x = permanents_with_subtype_you_control(g, item.controller, swamp) as u32;
    effects::damage_target_and_gain_life(g, item, x, x as i32)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], drain), ..oracle::TENDRILS_OF_CORRUPTION };
