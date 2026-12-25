use cantrip_api::*;
use cantrip_mechanics::{effects, exile_and_return_objects, targets};
use cantrip_oracle as oracle;

/// "Exile target creature you control, then return that card to the battlefield under its owner's control. It gains first strike
/// until end of turn" (CR 611.2a). "It" is the new object that returned (CR 400.7); a token does not return (CR 111.7).
fn exile_it_and_return_it_with_first_strike(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let returned = exile_and_return_objects(g, &[creature])?;
    instruction(g, |g| {
        for card in returned {
            effects::gain_until_end_of_turn(g, item.object, card, Keyword::FirstStrike);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE_YOU_CONTROL], exile_it_and_return_it_with_first_strike), ..oracle::JUSTICIARS_PORTAL };
