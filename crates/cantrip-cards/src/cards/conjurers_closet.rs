use cantrip_api::*;
use cantrip_mechanics::{effects, exile_and_return_under, targets, triggers};
use cantrip_oracle as oracle;

const RETURN_IT: Question = Question::new("Exile", "exile the creature and return it under your control?", "It comes back as a new creature", "Exile it", "Leave it");

/// "You may exile target creature you control, then return that card to the battlefield under your control." (CR 608.2c,
/// 400.7, 110.2a): the "may" is asked as the ability resolves, only if the target is still legal; the card comes back under
/// the ability's controller whoever owns it, and a token does not (CR 111.7).
fn exile_and_return_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&RETURN_IT))? {
        exile_and_return_under(g, creature, item.controller)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        exile_and_return_it,
        "At the beginning of your end step, you may exile target creature you control, then return that card to the battlefield under your control.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::CONJURERS_CLOSET
};
