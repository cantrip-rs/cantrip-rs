use cantrip_api::*;
use cantrip_mechanics::{copy, history};
use cantrip_oracle as oracle;

/// "You may have this creature enter as a copy of any creature card in a graveyard that was put there from the battlefield this turn,
/// except it's a Phyrexian in addition to its other types" (CR 614.1c, 707.2, 707.9b): a choice, not a target (CR 608.2d), among every
/// player's graveyard. "Put there from the battlefield this turn" is the card's latest move (CR 400.7), whatever it was as it died, so
/// long as it is a creature card now. With no such card nothing is asked.
fn enter_as_copy(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    let entering = entry.object;
    let mut candidates: Vec<ObjectId> = g.state().seats().flat_map(|p| history::put_into_graveyard_from_battlefield_this_turn(g, p)).collect();
    candidates.retain(|&card| g.chars(card).is(CardType::Creature));
    let phyrexian = |q: &dyn Query, copy: Copiable| copy.with_subtype(q.words(entering).subtype(Subtype::Phyrexian));
    copy::enter_as_copy_of_one_of(g, entry, &candidates, phyrexian, &copy::COPY_AS_ENTERS)
}

pub static CARD: CardDef = CardDef { enters_as_copy: Some(enter_as_copy), ..oracle::ACTIVATED_SLEEPER };
