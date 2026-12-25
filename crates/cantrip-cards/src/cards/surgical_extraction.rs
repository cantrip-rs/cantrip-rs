use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

/// "Choose target card in a graveyard other than a basic land card. Search its owner's graveyard, hand, and library for any number
/// of cards with the same name as that card and exile them. Then that player shuffles" (CR 701.23b, 201.2a): Extirpate's shape,
/// but any number of the name rather than all of it. The {B/P} cost is paid with {B} or 2 life, from the JSON.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let names = library::object_names(g, card);
    let owner = g.obj(card).owner;
    library::exile_any_number_named_from_graveyard_hand_and_library(g, item.controller, owner, item.object, &names)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(targets::card_in_a_graveyard_other_than_a_basic_land)], effect),
    ..oracle::SURGICAL_EXTRACTION
};
