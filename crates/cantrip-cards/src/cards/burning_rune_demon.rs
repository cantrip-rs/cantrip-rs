use cantrip_api::select::{part, Bits, Choice, SelectFn, Verdict};
use cantrip_api::*;
use cantrip_mechanics::library::{ask_may_search, object_names, put_found_into_hand, search};
use cantrip_mechanics::select::{up_to, Part, Selection, DIFFERENT_NAMES};
use cantrip_mechanics::{choose, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

const NAME: &str = "Burning-Rune Demon";

/// "Exactly two cards not named Burning-Rune Demon that have different names": two of them or, the search failing to find such a pair (CR
/// 701.23b), none, never one. A card may be taken only if another of the cards searched makes a pair with it, so that a card taken can always be
/// completed. The names are the cards' as they are in the library (CR 201.2a-b), a double-faced card's front one (the ruling).
fn a_pair_or_none(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    let names: Vec<Vec<&'static str>> = choice.candidates.iter().map(|&card| object_names(q, card)).collect();
    let may_be = |i: usize| !names[i].contains(&NAME);
    let addable = Bits::of(names.len(), |i| may_be(i) && (0..names.len()).any(|j| may_be(j) && !names[j].iter().any(|n| names[i].contains(n))));
    Verdict { complete: choice.selected.len() != 1, addable }
}

const A_PAIR_OR_NONE: Part = part(&(a_pair_or_none as SelectFn), 0, "exactly two, not named Burning-Rune Demon");

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for exactly two cards with different names?",
    "An opponent chooses one of them to go into your hand; the other goes into your graveyard",
    "Search",
    "Don't search",
);

/// "You may search your library for exactly two cards not named Burning-Rune Demon that have different names. If you do, reveal those
/// cards. An opponent chooses one of them. Put the chosen card into your hand and the other into your graveyard, then shuffle." (CR
/// 701.23, 701.20, 608.2d, 701.24a): declined, nothing is shuffled (the ruling); searched, the library is shuffled whatever was found.
fn may_search_for_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if !ask_may_search(g, you, item.object, &ASK)? {
        return Ok(());
    }
    let found = search(g, you, you, item.object, SearchDestination::Found, Selection::of(up_to(2), &[A_PAIR_OR_NONE, DIFFERENT_NAMES]))?;
    g.reveal(you, &found);
    let chosen = choose::opponent_chooses_one(g, you, item.object, Purpose::PutIntoHand, found.clone())?;
    put_found_into_hand(g, you, chosen.as_slice(), true);
    let other: Vec<ObjectId> = found.into_iter().filter(|&card| Some(card) != chosen).collect();
    g.put_into_graveyard(&other);
    g.shuffle(you);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        may_search_for_two,
        "When this creature enters, you may search your library for exactly two cards not named Burning-Rune Demon that have different names. If you do, reveal those cards. An opponent chooses one of them. Put the chosen card into your hand and the other into your graveyard, then shuffle.",
    )],
    ..oracle::BURNING_RUNE_DEMON
};
