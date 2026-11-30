//! `! BotN.Search()`: finding nothing is an answer the search must refuse. "Search your library for a card" has no quality
//! to fail at, so it takes one while the library has any; "a creature card" may always find nothing (CR 701.23b), so the
//! refusal of finding nothing fails there.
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
    static TABLE: OnceLock<CardTable> = OnceLock::new();
    let table = TABLE.get_or_init(|| CardTable::new([&TUTOR, &CREATURE_TUTOR, &BEAR, &FILLER]));
    let text = format!(
        "[Bot1 Deck]\n{tutor}\nSearch Filler x6\nProbe Bear\nSearch Filler x12\n\n[Bot2 Deck]\nSearch Filler x20\n\n[Actions]\nBot1.Hand.{tutor}.Cast\nBot1.Pass\nBot2.Pass\n{refusal}\nBot1.Search(Probe Bear)\n[T1 Bot1.Main2]\n\n[Expect]\nBot1.Hand.Count = 7\nBot1.Library.Count = 12\n"
    );
    run_on(&GameScript::parse(&text, "search-refusal").unwrap(), table).map(|_| ())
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
