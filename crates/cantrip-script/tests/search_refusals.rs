//! `! BotN.Search()`: finding nothing is an answer the search must refuse. "Search your library for a card" has no quality
//! to fail at, so it takes one while the library has any; "a creature card" may always find nothing (CR 701.23b), so the
//! refusal of finding nothing fails there. `! BotN.Search`, bare: the player is asked no library search before their next
//! priority.
use std::sync::OnceLock;

use cantrip_api::Game as Rules;
use cantrip_engine::*;
use cantrip_mechanics::library::find_to_hand;
use cantrip_mechanics::select;
use cantrip_script::{GameScript, ScriptFailure, run_on};

/// "Search your library for a card, put that card into your hand, then shuffle."
fn any_card(g: &mut dyn Rules, item: &StackItem) -> Result<(), Suspend> {
    find_to_hand(g, item.controller, item.object, select::CARD, false)?;
    Ok(())
}

/// "Search your library for a creature card, put that card into your hand, then shuffle."
fn creature_card(g: &mut dyn Rules, item: &StackItem) -> Result<(), Suspend> {
    find_to_hand(g, item.controller, item.object, select::CREATURE_CARD, false)?;
    Ok(())
}

static TUTOR: CardDef = CardDef {
    name: "Probe Tutor",
    oracle: true,
    has_cost: true,
    types: TypeSet::of(&[CardType::Sorcery]),
    spell: spell(&[], any_card),
    ..CardDef::BLANK
};
static CREATURE_TUTOR: CardDef = CardDef { name: "Probe Creature Tutor", spell: spell(&[], creature_card), ..TUTOR };

/// "Search your library for a card, put that card into your hand, then shuffle. Search your library for a card, put that card
/// into your hand, then shuffle.": two searches, each asked.
fn two_cards(g: &mut dyn Rules, item: &StackItem) -> Result<(), Suspend> {
    find_to_hand(g, item.controller, item.object, select::CARD, false)?;
    g.shuffle(item.controller);
    find_to_hand(g, item.controller, item.object, select::CARD, false)?;
    g.shuffle(item.controller);
    Ok(())
}
static TWICE_TUTOR: CardDef = CardDef { name: "Probe Twice Tutor", spell: spell(&[], two_cards), ..TUTOR };
static BEAR: CardDef = CardDef {
    name: "Probe Bear",
    oracle: true,
    has_cost: true,
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    ..CardDef::BLANK
};
static FILLER: CardDef = CardDef { name: "Search Filler", oracle: true, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

/// `tutor` cast from an opening hand, with Probe Bear among the library's cards, `refusal` said of its search, and the Bear
/// found.
fn play(tutor: &str, refusal: &str) -> Result<(), ScriptFailure> {
    play_around(tutor, refusal, "", 7)
}

/// `play`, with `after` written after the line that finds the Bear, and `hand` the cards in the hand at the end.
fn play_around(tutor: &str, refusal: &str, after: &str, hand: u32) -> Result<(), ScriptFailure> {
    static TABLE: OnceLock<CardTable> = OnceLock::new();
    let table = TABLE.get_or_init(|| CardTable::new([&TUTOR, &CREATURE_TUTOR, &TWICE_TUTOR, &BEAR, &FILLER]));
    let library = 19 - hand;
    let text = format!(
        "[Bot1 Deck]\n{tutor}\nSearch Filler x6\nProbe Bear\nSearch Filler x12\n\n[Bot2 Deck]\nSearch Filler x20\n\n[Actions]\nBot1.Hand.{tutor}.Cast\nBot1.Pass\nBot2.Pass\n{refusal}\nBot1.Search(Probe Bear)\n{after}\n[T1 Bot1.Main2]\n\n[Expect]\nBot1.Hand.Count = {hand}\nBot1.Library.Count = {library}\n"
    );
    run_on(&GameScript::parse(&text, "search-refusal").unwrap(), table).map(|_| ())
}

/// "If a player would search a library, that player searches the top four cards of that library instead" (CR 701.23f), on a land.
static CENSOR: CardDef = CardDef { name: "Probe Censor", search_portions: &[|_, _, _, _| Some(4)], ..FILLER };

/// A search that shows the library's top four cards though no effect replaces it with a search of those: the question alone
/// leaves the rest out.
fn shows_four(g: &mut dyn Rules, item: &StackItem) -> Result<(), Suspend> {
    let library: Vec<ObjectId> = g.state().zone(Zone::library(item.controller)).iter().take(4).copied().collect();
    let zones = ZoneKinds::of(&[ZoneKind::Library]);
    let question = RequestKind::SearchLibrary { source: item.object, library, rule: Box::new(select::CARD), destination: SearchDestination::Hand, zones };
    g.ask(item.controller, question)?;
    Ok(())
}
static FOUR_SHOWN: CardDef = CardDef { name: "Probe Four Shown", spell: spell(&[], shows_four), ..TUTOR };

/// `tutor` cast after a Probe Censor or a filler `land` was played, with Probe Bear the library's fifth card, and `refusal` said of
/// its search.
fn play_the_bear_fifth(tutor: &str, land: &str, refusal: &str) -> Result<(), ScriptFailure> {
    static TABLE: OnceLock<CardTable> = OnceLock::new();
    let table = TABLE.get_or_init(|| CardTable::new([&TUTOR, &FOUR_SHOWN, &CENSOR, &BEAR, &FILLER]));
    let text = format!(
        "[Bot1 Deck]\n{tutor}\nProbe Censor\nSearch Filler x9\nProbe Bear\nSearch Filler x8\n\n[Bot2 Deck]\nSearch Filler x20\n\n[Actions]\nBot1.Hand.{land}.Play\nBot1.Hand.{tutor}.Cast\nBot1.Pass\nBot2.Pass\n{refusal}\nBot1.Search(Search Filler)\n[T1 Bot1.Main2]\n\n[Expect]\nTurn = 1\n"
    );
    run_on(&GameScript::parse(&text, "search-refusal").unwrap(), table).map(|_| ())
}

/// A card below the cards searched instead of the whole library (CR 701.23f) is refused; one that is nowhere in the library still
/// proves nothing.
#[test]
fn a_card_below_the_cards_searched_instead_of_the_library_is_refused() {
    play_the_bear_fifth("Probe Tutor", "Probe Censor", "! Bot1.Search(Probe Bear)").unwrap();
    let failure = play_the_bear_fifth("Probe Tutor", "Probe Censor", "! Bot1.Search(Probe Tutor)").expect_err("it is not in the library");
    assert!(failure.message.contains("proves nothing"), "{}", failure.report);
}

/// Without such an effect the refusal stays strict: a card of the library that the question does not show proves nothing.
#[test]
fn a_library_card_the_question_does_not_show_proves_nothing_without_an_effect_that_limits_the_search() {
    let failure = play_the_bear_fifth("Probe Tutor", "Search Filler", "! Bot1.Search(Probe Bear)").expect_err("the whole library is searched");
    assert!(failure.message.contains("must not be findable"), "{}", failure.report);
    let failure = play_the_bear_fifth("Probe Four Shown", "Search Filler", "! Bot1.Search(Probe Bear)").expect_err("no effect limits the search");
    assert!(failure.message.contains("proves nothing"), "{}", failure.report);
}

#[test]
fn a_search_for_a_card_refuses_finding_nothing() {
    play("Probe Tutor", "! Bot1.Search()").unwrap();
}

#[test]
fn a_search_for_a_card_with_a_quality_may_find_nothing() {
    let failure = play("Probe Creature Tutor", "! Bot1.Search()").expect_err("finding nothing is allowed (CR 701.23b)");
    assert!(failure.message.contains("must not be an answer the search accepts"), "{}", failure.report);
}

/// `! Bot1.Search`, bare: the player is asked no library search before their next priority. After the tutor's one search it
/// holds; written where the search is still to come it fails, whatever the search may find - it is no refusal of finding
/// nothing, which `! Bot1.Search()` is.
#[test]
fn a_bare_search_refusal_holds_when_no_further_search_is_asked() {
    play_around("Probe Tutor", "", "! Bot1.Search", 7).unwrap();
}

#[test]
fn a_bare_search_refusal_fails_when_a_search_is_asked() {
    let failure = play("Probe Tutor", "! Bot1.Search").expect_err("the tutor asks a search");
    assert!(failure.message.contains("but the player was asked that question"), "{}", failure.report);
}

#[test]
fn a_bare_search_refusal_fails_when_the_resolution_asks_another_search() {
    play_around("Probe Twice Tutor", "", "", 8).unwrap();
    let failure = play_around("Probe Twice Tutor", "", "! Bot1.Search", 8).expect_err("the second search is asked");
    assert!(failure.message.contains("but the player was asked that question"), "{}", failure.report);
}