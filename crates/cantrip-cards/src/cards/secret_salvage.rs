use cantrip_api::*;
use cantrip_mechanics::{library, select, targets};
use cantrip_oracle as oracle;

/// "Target nonland card from your graveyard" (CR 115.1).
fn nonland_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CARD_IN_YOUR_GRAVEYARD.filter)(q, asker, t) && matches!(t, Target::Object(id) if !q.chars(id).is(CardType::Land))
}

/// "Exile target nonland card from your graveyard. Search your library for any number of cards with the same name as that card,
/// reveal them, put them into your hand, then shuffle." (CR 701.13a, 701.23, 201.2a): the card is read where the exile put it.
fn salvage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let exiled = g.exile(card);
    g.end_sentence();
    let rule = select::cards(select::ANY_NUMBER).with(select::same_name_as(exiled));
    library::find_to_hand(g, item.controller, item.object, rule, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[target(nonland_card_in_your_graveyard)], salvage), ..oracle::SECRET_SALVAGE };
