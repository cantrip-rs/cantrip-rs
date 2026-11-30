use cantrip_api::select::{part, Choice, SelectFn, Verdict};
use cantrip_api::*;
use cantrip_mechanics::select::{self, Part, Selection};
use cantrip_mechanics::{choose, same_name};
use cantrip_oracle as oracle;

/// "You may reveal exactly two cards you own with different names from outside the game. An opponent chooses one of them.
/// You put that card into your hand."
///
/// Reveal the owned pair together; only the opponent's pick enters the game (CR 108.3b, 400.11, 701.20).
fn reveal_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let outside = g.outside_the_game(you);
    let Some([first, second]) = pair(g, you, item.object, &outside)? else {
        return Ok(());
    };
    g.reveal(you, &[first, second]);
    if let Some(card) = choose::opponent_chooses_one(g, you, item.object, Purpose::PutIntoHand, vec![first, second])? {
        g.bring_into_hand_revealed(&[card]);
    }
    Ok(())
}

/// A first card that has a partner: some card among those outside the game whose name it does not share (CR 201.2b).
fn has_a_differently_named_partner(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| choice.candidates.iter().any(|&other| !same_name(q, other, card)))
}

const PAIRABLE: Part = part(&(has_a_differently_named_partner as SelectFn), 0, "");

/// "You may": up to one first card, choosing none being declining.
const FIRST: Selection = Selection::of(select::up_to(1), &[PAIRABLE]);

/// The second card: one whose name the first card, `first` its id, does not share (CR 201.2a-b).
fn named_differently_from(q: &dyn Query, choice: &Choice, first: u32) -> Verdict {
    Verdict::each(choice, |card| !same_name(q, card, ObjectId(first)))
}

/// Choose a pairable first card, then a differently named partner (CR 608.2d). Cards have different names only if no
/// two of them share a name (CR 201.2b), and a card with a name in common has the same name even with additional
/// names (CR 201.2a), so a split card and a card named for one half do not pair: `same_name` decides. Both choices are
/// made in view of every card outside the game, and the first is asked whenever there is one: the sideboard is hidden
/// from the other players (CR 400.2), and asking only when a pair exists would tell them that one does. Declining, or
/// having no legal pair, returns `None`; neither card is revealed yet.
fn pair(g: &mut dyn Game, player: PlayerId, source: ObjectId, outside: &[ObjectId]) -> Result<Option<[ObjectId; 2]>, Suspend> {
    let Some(first) = choose::select(g, player, source, Purpose::Reveal, outside.to_vec(), FIRST)?.first().copied() else {
        return Ok(None);
    };
    let second = Selection::new(select::exactly(1)).with(part(&(named_differently_from as SelectFn), first.0, "with a different name"));
    Ok(choose::select(g, player, source, Purpose::Reveal, outside.to_vec(), second)?.first().copied().map(|second| [first, second]))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], reveal_two),
    ..oracle::EXTRAPOLATE_THE_IMPOSSIBLE
};
