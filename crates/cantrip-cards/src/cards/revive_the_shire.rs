use cantrip_api::*;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

/// "Return target permanent card from your graveyard to your hand. Create a Food token." The one target illegal on resolution makes
/// the whole spell do nothing (CR 608.2b), so no Food is made either.
fn revive_the_shire(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    g.return_to_hand(&[card]);
    tokens::create_a_food_token(g, item)
}

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PERMANENT_CARD_IN_YOUR_GRAVEYARD], revive_the_shire), ..oracle::REVIVE_THE_SHIRE };
