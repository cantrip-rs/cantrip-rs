use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

/// "A nonartifact, nonland card name".
const NONARTIFACT_NONLAND: NameKind = NameKind { non_types: TypeSet::of(&[CardType::Artifact, CardType::Land]), ..NameKind::ANY };

/// "Choose a nonartifact, nonland card name. Search target player's graveyard, hand, and library for any number of cards with
/// that name and exile them. That player shuffles, then draws a card for each card exiled from their hand this way." (CR 201.4,
/// 701.23, 701.24): the name is chosen as it resolves (CR 608.2c), and the caster may leave any of them (CR 701.23b). Only the
/// cards that reached exile from the hand count for the draw. With the target illegal nothing happens (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let ask = RequestKind::ChooseName { source: item.object, looked_at: Vec::new(), suggestion: None, kind: NONARTIFACT_NONLAND };
    // A card has "that name" when it is the card name chosen; with no name chosen nothing has it.
    let names: Vec<&'static str> = match g.ask(you, ask)? { Answer::Name(Some(wanted)) => vec![g.card(wanted).name], _ => Vec::new() };
    let from_hand = library::exile_any_number_named_from_graveyard_hand_and_library(g, you, player, item.object, &names)?;
    g.draw(player, from_hand);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], effect), ..oracle::LOST_LEGACY };
