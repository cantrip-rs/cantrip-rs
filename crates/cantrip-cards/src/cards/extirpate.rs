use cantrip_api::*;
use cantrip_mechanics::{lands, library, targets};
use cantrip_oracle as oracle;

/// "Target card in a graveyard other than a basic land card" (CR 115.1, 205.4a): any player's graveyard; a nonbasic land card is
/// one, and so is a basic card that isn't a land.
fn card_in_a_graveyard_but_a_basic_land(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CARD_IN_A_GRAVEYARD.filter)(q, asker, t) && t.object().is_some_and(|card| !lands::is_basic_land_card(q, card))
}

/// "Search its owner's graveyard, hand, and library for all cards with the same name as that card and exile them. Then that
/// player shuffles" (CR 701.23b, 201.2a): the target is in that graveyard and goes with the others. Nothing is searched if it is
/// no longer a legal target (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let names = library::object_names(g, card);
    let owner = g.obj(card).owner;
    library::exile_all_named_from_graveyard_hand_and_library(g, item.controller, owner, item.object, &names)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // Split second (CR 702.61a): the core enforces it while this is on the stack.
    keywords: Keywords::of(&[Keyword::SplitSecond]),
    spell: spell(&[target(card_in_a_graveyard_but_a_basic_land)], effect),
    ..oracle::EXTIRPATE
};
