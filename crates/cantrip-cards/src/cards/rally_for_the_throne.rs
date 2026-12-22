use cantrip_api::*;
use cantrip_mechanics::{creatures_you_control, effects, spent, tokens};
use cantrip_oracle as oracle;

/// "Create two 1/1 white Human creature tokens." (CR 111.1)
///
/// "Adamant — If at least three white mana was spent to cast this spell, you gain 1 life for each creature you control." (CR 207.2c, 119.3): one
/// gain, counted once the Humans are there, so they count too (CR 608.2c, 608.2h).
fn two_humans_then_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::HUMAN, 2)?;
    if spent::three::<{ Mana::W as u8 }>(g, item.object) {
        let creatures = creatures_you_control(g, item.controller) as i32;
        effects::gain_life(g, item, creatures)?;
    }
    Ok(())
}

/// The Human token is a card of its own (CR 111.4).
pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN];

pub static CARD: CardDef = CardDef { spell: spell(&[], two_humans_then_life), ..oracle::RALLY_FOR_THE_THRONE };
