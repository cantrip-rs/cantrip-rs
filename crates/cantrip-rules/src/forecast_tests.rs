//! Forecast (CR 702.57): an ability activated from a hand "only during the upkeep step of the card's owner and only once each
//! turn", whose card stays revealed there "until it leaves the player's hand or until a step or phase that isn't an upkeep step
//! begins, whichever comes first" (`hand_visibility::cards`). Test-only cards: one with a forecast ability, and one whose
//! ability from the hand has the same limits and is no forecast.

use crate::actions::priority_options;
use crate::activate::activate;
use crate::{Cx, Game, Setup, ops};
use cantrip_api::*;

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

fn nothing(_: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> {
    Ok(())
}

static FORECASTER: CardDef = CardDef {
    name: "Forecast Test Forecaster",
    types: TypeSet::of(&[CardType::Sorcery]),
    abilities: &[ability(Cost::NONE, nothing, "Forecast \u{2014} {0}, Reveal this card from your hand: Nothing happens.")
        .condition(cantrip_mechanics::your_upkeep)
        .forecast()],
    ..CardDef::BLANK
};
/// The same ability with no keyword: "Activate only during your upkeep and only once each turn."
static PLAIN: CardDef = CardDef {
    name: "Forecast Test Plain",
    abilities: &[ability(Cost::NONE, nothing, "{0}: Nothing happens. Activate only during your upkeep and only once each turn.")
        .condition(cantrip_mechanics::your_upkeep)
        .from(ZoneKind::Hand)
        .once_each_turn()],
    ..FORECASTER
};

/// Your upkeep, begun, with priority yours.
fn upkeep() -> Game {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FORECASTER, &PLAIN])));
    let mut game = Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
    game.state.update_player(YOU, |p| p.turn_began = 1);
    game.state.update_player(THEM, |p| p.turn_began = 1);
    turn(&mut game, 1, YOU);
    game
}

/// `active`'s turn `number` comes to its upkeep.
fn turn(game: &mut Game, number: u32, active: PlayerId) {
    game.state.update_turn(|t| {
        t.number = number;
        t.active = active;
        t.priority = YOU;
    });
    step(game, Step::Untap);
    step(game, Step::Upkeep);
}

fn step(game: &mut Game, step: Step) {
    game.state.update_turn(|t| t.set_step(step));
    cx(game).record(Event::StepBegan { step });
}

fn cx(game: &mut Game) -> Cx<'_> {
    Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

fn put(game: &mut Game, def: &'static CardDef, zone: Zone) -> ObjectId {
    let id = game.state.push_obj(Obj::new(game.cards.id_of(def), zone.player, zone));
    game.state.zone_push(zone, id);
    id
}

fn offered(game: &mut Game, card: ObjectId) -> bool {
    priority_options(&mut cx(game), YOU).iter().any(|o| o.kind == ActionKind::ActivateAbility && o.source == Some(card))
}

fn forecast(game: &mut Game, card: ObjectId) {
    assert!(offered(game, card), "the forecast is offered");
    let ability = game.chars(card).abilities().next().expect("its ability");
    activate(&mut cx(game), YOU, card, ability, 0, &[], None, None, None).expect("an offered ability is activated");
}

fn shown_to(game: &Game, player: PlayerId, card: ObjectId) -> usize {
    game.log.iter().filter(|r| matches!(r.event, Event::Shown { player: p, card: c } if p == player && c == card)).count()
}

/// CR 702.57a-b: only from a hand, only during its owner's upkeep.
#[test]
fn it_is_activated_from_the_hand_during_its_owners_upkeep_alone() {
    let mut game = upkeep();
    let card = put(&mut game, &FORECASTER, Zone::hand(YOU));
    let buried = put(&mut game, &FORECASTER, Zone::graveyard(YOU));
    assert!(offered(&mut game, card));
    assert!(!offered(&mut game, buried), "not from a graveyard");
    for other in [Step::Draw, Step::PrecombatMain, Step::End] {
        step(&mut game, other);
        assert!(!offered(&mut game, card), "{other:?}");
    }
    turn(&mut game, 2, THEM);
    assert!(!offered(&mut game, card), "another player's upkeep");
}

/// CR 702.57b, 602.5b, 400.7: once each turn for each card, an upkeep added to the turn included; a card that left the hand and
/// came back is a new object with its ability unused, and the next turn allows it again.
#[test]
fn each_card_forecasts_once_each_turn() {
    let mut game = upkeep();
    let card = put(&mut game, &FORECASTER, Zone::hand(YOU));
    let twin = put(&mut game, &FORECASTER, Zone::hand(YOU));
    forecast(&mut game, card);
    assert!(!offered(&mut game, card));
    forecast(&mut game, twin);
    assert!(!offered(&mut game, twin));
    step(&mut game, Step::Upkeep);
    assert!(!offered(&mut game, card), "an additional upkeep of the same turn");
    let away = ops::move_together(&mut cx(&mut game), &[ops::Moving::to(card, Zone::graveyard(YOU))], ZoneReason::Other)[0];
    let back = ops::move_together(&mut cx(&mut game), &[ops::Moving::to(away, Zone::hand(YOU))], ZoneReason::Other)[0];
    assert!(offered(&mut game, back), "a new object");
    turn(&mut game, 3, YOU);
    assert!(offered(&mut game, twin), "another turn");
}

/// CR 702.57b: the card is public from its activation, its twin is not, and the other player is shown it once; the next step
/// that isn't an upkeep ends that, and an upkeep after it doesn't bring it back.
#[test]
fn the_card_stays_revealed_until_a_step_that_isnt_an_upkeep_begins() {
    let mut game = upkeep();
    let card = put(&mut game, &FORECASTER, Zone::hand(YOU));
    let twin = put(&mut game, &FORECASTER, Zone::hand(YOU));
    assert!(game.revealed_hand_cards().is_empty());
    forecast(&mut game, card);
    assert_eq!(game.revealed_hand_cards(), [card]);
    assert_eq!(game.revealed_hands(), 0, "the hand is not public as a whole");
    assert!(ops::seen_by_all(&cx(&mut game), card, false) && !ops::seen_by_all(&cx(&mut game), twin, false));
    while game.state.stack_pop().is_some() {}
    assert_eq!(game.revealed_hand_cards(), [card], "whatever has become of the ability");
    crate::hand_visibility::sync(&mut cx(&mut game));
    crate::hand_visibility::sync(&mut cx(&mut game));
    assert_eq!((shown_to(&game, THEM, card), shown_to(&game, YOU, card), shown_to(&game, THEM, twin)), (1, 0, 0));
    step(&mut game, Step::Upkeep);
    assert_eq!(game.revealed_hand_cards(), [card], "an upkeep begins right after this one");
    step(&mut game, Step::Draw);
    assert!(game.revealed_hand_cards().is_empty());
    assert!(!ops::seen_by_all(&cx(&mut game), card, false));
    step(&mut game, Step::Upkeep);
    assert!(game.revealed_hand_cards().is_empty(), "it ended as the draw step began");
}

/// CR 702.57b, 400.7, 603.10a: a forecast card leaves a public hand, and is hidden again if it comes back.
#[test]
fn leaving_the_hand_ends_the_reveal() {
    let mut game = upkeep();
    let card = put(&mut game, &FORECASTER, Zone::hand(YOU));
    let twin = put(&mut game, &FORECASTER, Zone::hand(YOU));
    forecast(&mut game, card);
    let away = ops::move_together(
        &mut cx(&mut game),
        &[ops::Moving::to(card, Zone::library(YOU)), ops::Moving::to(twin, Zone::library(YOU))],
        ZoneReason::Other,
    );
    let left_public = |game: &Game, card: ObjectId| {
        game.log.iter().find_map(|r| match r.event {
            Event::ZoneChange { old, from_revealed_hand, .. } if old == card => Some(from_revealed_hand),
            _ => None,
        })
    };
    assert_eq!((left_public(&game, card), left_public(&game, twin)), (Some(true), Some(false)));
    ops::move_together(&mut cx(&mut game), &[ops::Moving::to(away[0], Zone::hand(YOU))], ZoneReason::Other);
    assert!(game.revealed_hand_cards().is_empty());
}

/// CR 602.2a, RX-7: another ability activated from a hand shows its card once and doesn't keep it revealed.
#[test]
fn an_ability_that_is_no_forecast_keeps_nothing_revealed() {
    let mut game = upkeep();
    let card = put(&mut game, &PLAIN, Zone::hand(YOU));
    forecast(&mut game, card);
    assert!(game.log.iter().any(|r| matches!(r.event, Event::Revealed { player: YOU, card: c } if c == card)));
    assert!(game.revealed_hand_cards().is_empty());
}

/// The reveal is read from the history, so an activation taken back takes it back too.
#[test]
fn an_activation_undone_hides_the_card_again() {
    let mut game = upkeep();
    let card = put(&mut game, &FORECASTER, Zone::hand(YOU));
    let (mark, log) = (game.state.mark(), game.log.len());
    forecast(&mut game, card);
    assert_eq!(game.revealed_hand_cards(), [card]);
    game.state.revert(mark);
    game.log.truncate(log);
    assert!(game.revealed_hand_cards().is_empty());
    assert!(offered(&mut game, card), "and it may be activated");
}

/// CR 104.4b, RX-4: a card kept revealed asks nothing of the past that tells the rounds of a loop apart (`loops`).
#[test]
fn a_card_kept_revealed_is_no_question_about_the_past() {
    let mut game = upkeep();
    let card = put(&mut game, &FORECASTER, Zone::hand(YOU));
    forecast(&mut game, card);
    cantrip_api::history::take_reads();
    crate::hand_visibility::sync(&mut cx(&mut game));
    assert_eq!(game.revealed_hand_cards(), [card]);
    assert_eq!(cantrip_api::history::take_reads(), 0);
}
