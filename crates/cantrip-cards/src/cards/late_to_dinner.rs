use cantrip_api::*;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

/// "Return target creature card from your graveyard to the battlefield. Create a Food token." The target is the only one, so an
/// illegal target on resolution means the whole spell does nothing (CR 608.2b) and no Food is made.
fn late_to_dinner(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    g.put_onto_battlefield(card, item.controller, false)?;
    tokens::create_a_food_token(g, item)
}

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD], late_to_dinner), ..oracle::LATE_TO_DINNER };
