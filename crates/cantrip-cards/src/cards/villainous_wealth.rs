use cantrip_api::*;
use cantrip_mechanics::{choose, targets};
use cantrip_oracle as oracle;

/// "Target opponent exiles the top X cards of their library. You may cast any number of spells with mana value X or less from
/// among them without paying their mana costs." (CR 608.2g, 107.3) X is the one announced for this spell; you are its
/// controller as it resolves, who casts them (`choose::exile_top_and_cast_free_within`).
fn exile_and_cast_free(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    choose::exile_top_and_cast_free_within(g, item.controller, item.object, opponent, item.x)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::OPPONENT], exile_and_cast_free), ..oracle::VILLAINOUS_WEALTH };
