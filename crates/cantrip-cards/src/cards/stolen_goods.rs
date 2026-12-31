use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

/// "Target opponent exiles cards from the top of their library until they exile a nonland card. Until end of turn, you may cast
/// that card without paying its mana cost" (CR 701.13a, 118.9, 601.3): the card is the nonland one the exiling stopped on, and
/// the permission lasts until the end of the turn, not only this resolution. Only that card is granted; with none, nothing is.
fn exile_until_nonland_then_may_cast_it_free(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let Some(card) = library::exile_until_any_nonland(g, opponent, None) else { return Ok(()) };
    let grant = PlayGrant { instead: Some(ManaCost::ZERO), expiry: Expiry::EndOfTurn, ..PlayGrant::CAST };
    g.allow_play(card, item.controller, grant);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::OPPONENT], exile_until_nonland_then_may_cast_it_free), ..oracle::STOLEN_GOODS };
