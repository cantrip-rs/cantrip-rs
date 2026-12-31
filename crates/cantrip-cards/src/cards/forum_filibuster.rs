use cantrip_api::*;
use cantrip_mechanics::{targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Return target Aura or Equipment card from your graveyard to the battlefield attached to that token" (CR 303.4i): the token is
/// the reflexive trigger's subject, the one the upkeep created. An Aura or Equipment that could not be attached to it stays in the
/// graveyard; nothing happens if the card is no longer there or the token has left (CR 608.2b, 400.7).
fn return_attached_to_that_token(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(token) = item.subject else { return Ok(()) };
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    if g.could_enter_attached(card, item.controller, token) {
        g.put_onto_battlefield_attached(card, item.controller, token)?;
    }
    Ok(())
}

/// "At the beginning of your upkeep, create a 2/1 white and black Inkling creature token with flying. When you do, return up to one
/// target Aura or Equipment card from your graveyard to the battlefield attached to that token." The reflexive trigger is put on the
/// stack once, for the token, and its target is chosen then (CR 603.12).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        |g, item| tokens::create_and_when_you_do(g, item, &tokens::INKLING_2_1, 1),
        "At the beginning of your upkeep, create a 2/1 white and black Inkling creature token with flying. When you do, return up to one target Aura or Equipment card from your graveyard to the battlefield attached to that token.",
    )],
    delayed: &[delayed_trigger(
        return_attached_to_that_token,
        "When you do, return up to one target Aura or Equipment card from your graveyard to the battlefield attached to that token.",
    )
    .targets(&[up_to_one(targets::aura_or_equipment_card_in_your_graveyard)])],
    ..oracle::FORUM_FILIBUSTER
};

pub static EXTRA: &[&CardDef] = &[&tokens::INKLING_2_1];
