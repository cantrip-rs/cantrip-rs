//! "Whenever day becomes night or night becomes day" (CR 732.1a) and "if it's neither day nor night, it becomes day as this
//! enters" (CR 603.6d, 614.12), over test cards: one event for each change from the one to the other, whatever makes it and
//! however many permanents it turns over, told once they are turned; none for a game that was neither, nor for one told to be
//! what it is; and a game that is neither becomes day as the permanent arrives, never for an entry sent elsewhere or a
//! permanent that would have lost its abilities.

use crate::{Cx, Game, Setup, day_night};
use cantrip_api::*;

const YOU: PlayerId = PlayerId(0);

fn nothing(_: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> {
    Ok(())
}

fn day_or_night_changed(_: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::DayNightChanged { .. } => Fired::PLAIN,
        _ => None,
    }
}

fn becomes_day(_: &mut dyn cantrip_api::Game, entering: &mut Entering) -> Result<(), Suspend> {
    entering.becomes_day = true;
    Ok(())
}

/// "If it's neither day nor night, it becomes day as this enters. If you do, put it into your graveyard instead."
fn becomes_day_then_elsewhere(g: &mut dyn cantrip_api::Game, entering: &mut Entering) -> Result<(), Suspend> {
    becomes_day(g, entering)?;
    entering.instead = Some(Zone::graveyard(g.state().obj(entering.object).owner));
    Ok(())
}

static WATCHER: CardDef = CardDef {
    name: "Day Night Test Watcher",
    types: TypeSet::of(&[CardType::Artifact]),
    enters: Some(becomes_day),
    abilities: &[triggered(when(EventMask::DAY_NIGHT_CHANGED, day_or_night_changed), nothing, "Whenever day becomes night or night becomes day, nothing.")],
    ..CardDef::BLANK
};
static ELSEWHERE: CardDef = CardDef { name: "Day Night Test Elsewhere", enters: Some(becomes_day_then_elsewhere), ..WATCHER };
static NIGHT_FACE: CardDef = CardDef {
    name: "Day Night Test Nightbound",
    types: TypeSet::of(&[CardType::Creature]),
    keywords: Keywords::of(&[Keyword::Nightbound]),
    power: Some(3),
    toughness: Some(3),
    ..CardDef::BLANK
};
static DAY_FACE: CardDef = CardDef {
    name: "Day Night Test Daybound",
    types: TypeSet::of(&[CardType::Creature]),
    keywords: Keywords::of(&[Keyword::Daybound]),
    power: Some(2),
    toughness: Some(2),
    back: Some(&NIGHT_FACE),
    ..CardDef::BLANK
};

fn artifact(_: &dyn LayerQuery, _: ObjectId, _: ObjectId, chars: &Chars) -> bool {
    chars.is(CardType::Artifact)
}
static HUMBLER: CardDef = CardDef {
    name: "Day Night Test Humbler",
    types: TypeSet::of(&[CardType::Enchantment]),
    statics: &[loses_all_abilities(artifact, "Artifacts lose all abilities.")],
    ..CardDef::BLANK
};

fn game(now: DayNight) -> Game {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&WATCHER, &ELSEWHERE, &DAY_FACE, &NIGHT_FACE, &HUMBLER])));
    let mut game = Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
    game.state.update_turn(|t| {
        t.number = 3;
        t.active = YOU;
        t.priority = YOU;
        t.day_night = now;
        t.set_step(Step::PrecombatMain);
    });
    game
}

fn put(game: &mut Game, def: &'static CardDef, zone: Zone) -> ObjectId {
    let id = game.state.push_obj(Obj::new(game.cards.id_of(def), YOU, zone));
    game.state.zone_push(zone, id);
    game.state.see_statics();
    id
}

fn cx(game: &mut Game) -> Cx<'_> {
    Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

/// The changes told, in order.
fn changes(game: &Game) -> Vec<DayNight> {
    game.log.iter().filter_map(|r| if let Event::DayNightChanged { now } = r.event { Some(now) } else { None }).collect()
}

/// `card` from your graveyard onto the battlefield, and the designation then.
fn enters(game: &mut Game, def: &'static CardDef) -> DayNight {
    let card = put(game, def, Zone::graveyard(YOU));
    cantrip_api::Game::put_onto_battlefield(&mut cx(game), card, YOU, false).expect("nothing is asked");
    game.state.turn.day_night
}

#[test]
fn a_change_is_one_event_after_everything_it_turns_over() {
    let mut game = game(DayNight::Day);
    let wolves = [put(&mut game, &DAY_FACE, Zone::BATTLEFIELD), put(&mut game, &DAY_FACE, Zone::BATTLEFIELD)];
    put(&mut game, &WATCHER, Zone::BATTLEFIELD);
    day_night::become_designation(&mut cx(&mut game), DayNight::Night).unwrap();
    assert!(wolves.iter().all(|&w| game.state.obj(w).transformed));
    assert_eq!(changes(&game), [DayNight::Night]);
    let told = game.log.iter().position(|r| matches!(r.event, Event::DayNightChanged { .. })).unwrap();
    let last_turned = game.log.iter().rposition(|r| matches!(r.event, Event::Transformed { .. })).unwrap();
    assert!(last_turned < told);
    assert_eq!(game.state.triggers.len(), 1, "once for the change, not once for each wolf");
    day_night::become_designation(&mut cx(&mut game), DayNight::Day).unwrap();
    assert!(wolves.iter().all(|&w| !game.state.obj(w).transformed));
    assert_eq!(changes(&game), [DayNight::Night, DayNight::Day]);
    assert_eq!(game.state.triggers.len(), 2);
}

#[test]
fn a_game_that_was_neither_has_not_changed_from_day_or_night() {
    for first in [DayNight::Day, DayNight::Night] {
        let mut game = game(DayNight::Neither);
        put(&mut game, &WATCHER, Zone::BATTLEFIELD);
        day_night::become_designation(&mut cx(&mut game), first).unwrap();
        assert_eq!(game.state.turn.day_night, first);
        assert!(changes(&game).is_empty(), "{first:?}");
        assert!(game.state.triggers.is_empty(), "{first:?}");
    }
}

#[test]
fn a_game_told_to_be_what_it_is_has_not_changed() {
    let mut game = game(DayNight::Night);
    put(&mut game, &WATCHER, Zone::BATTLEFIELD);
    day_night::become_designation(&mut cx(&mut game), DayNight::Night).unwrap();
    assert!(changes(&game).is_empty());
    assert!(game.state.triggers.is_empty());
}

/// CR 732.2a: the untap step's check is a change as an effect's is.
#[test]
fn the_untap_steps_check_tells_of_its_change() {
    let mut game = game(DayNight::Day);
    put(&mut game, &WATCHER, Zone::BATTLEFIELD);
    day_night::check_untap_step(&mut cx(&mut game)).unwrap();
    assert_eq!(changes(&game), [DayNight::Night]);
    assert_eq!(game.state.triggers.len(), 1);
    // Night again, and no two spells cast: it stays night (CR 732.2b).
    day_night::check_untap_step(&mut cx(&mut game)).unwrap();
    assert_eq!(changes(&game), [DayNight::Night]);
}

#[test]
fn a_game_that_is_neither_becomes_day_as_it_enters_and_no_change_is_told() {
    let mut game = game(DayNight::Neither);
    assert_eq!(enters(&mut game, &WATCHER), DayNight::Day);
    assert!(changes(&game).is_empty());
    assert!(game.state.triggers.is_empty());
}

#[test]
fn a_game_that_is_night_stays_night_as_it_enters() {
    let mut game = game(DayNight::Night);
    assert_eq!(enters(&mut game, &WATCHER), DayNight::Night);
    assert!(changes(&game).is_empty());
}

#[test]
fn an_entry_sent_elsewhere_makes_it_nothing() {
    let mut game = game(DayNight::Neither);
    let card = put(&mut game, &ELSEWHERE, Zone::hand(YOU));
    cantrip_api::Game::put_onto_battlefield(&mut cx(&mut game), card, YOU, false).expect("nothing is asked");
    assert!(game.state.battlefield().is_empty());
    assert_eq!(game.state.turn.day_night, DayNight::Neither);
}

/// CR 614.12: it is judged as it would exist on the battlefield, where it would have no such ability.
#[test]
fn one_that_would_have_lost_its_abilities_makes_it_nothing() {
    let mut game = game(DayNight::Neither);
    put(&mut game, &HUMBLER, Zone::BATTLEFIELD);
    assert_eq!(enters(&mut game, &WATCHER), DayNight::Neither);
}
