//! A clash (CR 701.30) is announced as `Event::Clashed` for each of the two players once their cards are where they put them,
//! saying who won: only a strictly higher mana value wins, and any card beats an empty library (CR 701.30d). Test-only cards: a
//! creature with "clash with an opponent. If you win, put a +1/+1 counter on this creature" that grows, too, whenever its
//! controller wins a clash, and spells of mana value 0, 2 and 3.

use crate::{Game, Setup};
use cantrip_api::*;
use cantrip_mechanics::clash;
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);
const OPPONENT: PlayerId = PlayerId(1);

fn grow(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::PlusOne, 10);
    Ok(())
}

static CLASHER: CardDef = CardDef {
    name: "Clash Test Clasher",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    abilities: &[
        ability(Cost::NONE, clash::grow_if_you_win, "Clash with an opponent. If you win, put a +1/+1 counter on this creature."),
        triggered(clash::YOU_WIN_A_CLASH, grow, "Whenever you win a clash, put ten +1/+1 counters on this creature."),
    ],
    ..CardDef::BLANK
};
static FREE: CardDef = CardDef { name: "Clash Test Free Spell", types: TypeSet::of(&[CardType::Sorcery]), cost: mana("{0}"), ..CardDef::BLANK };
static CHEAP: CardDef = CardDef { name: "Clash Test Cheap Spell", types: TypeSet::of(&[CardType::Sorcery]), cost: mana("{2}"), ..CardDef::BLANK };
static DEAR: CardDef = CardDef { name: "Clash Test Dear Spell", types: TypeSet::of(&[CardType::Sorcery]), cost: mana("{3}"), ..CardDef::BLANK };

/// A game at your first main phase, each library holding only the cards given (first = top), and a clasher under each player's
/// control: yours, and the opponent's.
fn game(yours: &[&'static CardDef], theirs: &[&'static CardDef]) -> (Game, ObjectId, ObjectId) {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&CLASHER, &FREE, &CHEAP, &DEAR])));
    let cheap = table.id_of(&CHEAP);
    let mut g = Game::new(table, &Setup { decks: vec![vec![cheap; 20], vec![cheap; 20]], ..Default::default() });
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    g.state.update_turn(|t| {
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    g.state.frame_push(Frame::new(FrameKind::Priority));
    g.state.update_player(YOU, |p| p.turn_began = 1);
    for (player, library) in [(YOU, yours), (OPPONENT, theirs)] {
        while let Some(&card) = g.state.zone(Zone::library(player)).first() {
            g.state.zone_remove(Zone::library(player), card);
        }
        for def in library.iter().rev() {
            let id = g.state.push_obj(Obj::new(g.cards.id_of(def), player, Zone::library(player)));
            g.state.zone_insert(Zone::library(player), 0, id);
        }
    }
    let clasher = |g: &mut Game, player: PlayerId| {
        let mut obj = Obj::new(g.cards.id_of(&CLASHER), player, Zone::BATTLEFIELD);
        obj.timestamp = g.state.timestamp();
        let id = g.state.push_obj(obj);
        g.state.zone_push(Zone::BATTLEFIELD, id);
        id
    };
    let (mine, other) = (clasher(&mut g, YOU), clasher(&mut g, OPPONENT));
    (g, mine, other)
}

/// Activates your clasher and plays the stack out, each player asked putting their card on the bottom. The players asked, in
/// order, and who clashed, in order, with whether they won.
fn play(g: &mut Game, source: ObjectId) -> (Vec<PlayerId>, Vec<(PlayerId, bool)>) {
    let start = g.log.len();
    g.run();
    let r = g.pending().cloned().expect("a question");
    let RequestKind::Priority { options } = &r.kind else { panic!("unexpected {:?}", r.kind) };
    let option = options.iter().find(|o| o.kind == ActionKind::ActivateAbility && o.source == Some(source)).expect("the ability is offered");
    g.answer(r.id, r.player, Answer::Act(Action::of(option))).unwrap();
    let mut asked = Vec::new();
    for _ in 0..30 {
        g.run();
        let r = g.pending().cloned().expect("a question");
        let answer = match &r.kind {
            RequestKind::Priority { .. } if g.state.stack.is_empty() => break,
            RequestKind::Priority { .. } => Answer::Pass,
            RequestKind::May { .. } => {
                asked.push(r.player);
                Answer::Yes
            }
            other => panic!("unexpected {other:?}"),
        };
        g.answer(r.id, r.player, answer).unwrap();
    }
    let clashed = g.log[start..].iter().filter_map(|r| if let Event::Clashed { player, won } = r.event { Some((player, won)) } else { None }).collect();
    (asked, clashed)
}

fn counters(g: &Game, id: ObjectId) -> i32 {
    g.state.obj(id).counters(CounterKind::PlusOne)
}

fn library(g: &Game, player: PlayerId) -> Vec<&'static str> {
    g.state.zone(Zone::library(player)).iter().map(|&c| g.cards.get(g.state.obj(c).card).name).collect()
}

#[test]
fn the_higher_mana_value_wins_and_both_players_have_clashed() {
    let (mut g, mine, other) = game(&[&DEAR, &FREE], &[&CHEAP, &FREE]);
    let (asked, clashed) = play(&mut g, mine);
    assert_eq!(asked, vec![YOU, OPPONENT], "the active player chooses first (CR 701.30c)");
    assert_eq!(clashed, vec![(YOU, true), (OPPONENT, false)]);
    assert_eq!(library(&g, YOU), vec![FREE.name, DEAR.name]);
    assert_eq!(library(&g, OPPONENT), vec![FREE.name, CHEAP.name]);
    assert_eq!((counters(&g, mine), counters(&g, other)), (11, 0), "the counter for winning, and your trigger's ten");
}

#[test]
fn an_opponent_wins_the_clash_you_began() {
    let (mut g, mine, other) = game(&[&CHEAP], &[&DEAR]);
    let (_, clashed) = play(&mut g, mine);
    assert_eq!(clashed, vec![(YOU, false), (OPPONENT, true)]);
    assert_eq!((counters(&g, mine), counters(&g, other)), (0, 10), "their trigger sees that they won");
}

#[test]
fn nobody_wins_with_equal_mana_values() {
    let (mut g, mine, other) = game(&[&CHEAP], &[&CHEAP]);
    let (_, clashed) = play(&mut g, mine);
    assert_eq!(clashed, vec![(YOU, false), (OPPONENT, false)]);
    assert_eq!((counters(&g, mine), counters(&g, other)), (0, 0));
}

#[test]
fn a_card_of_mana_value_zero_beats_an_empty_library_whose_player_is_not_asked() {
    let (mut g, mine, _) = game(&[&FREE], &[]);
    let (asked, clashed) = play(&mut g, mine);
    assert_eq!(asked, vec![YOU]);
    assert_eq!(clashed, vec![(YOU, true), (OPPONENT, false)]);

    let (mut g, mine, _) = game(&[], &[&FREE]);
    let (asked, clashed) = play(&mut g, mine);
    assert_eq!(asked, vec![OPPONENT]);
    assert_eq!(clashed, vec![(YOU, false), (OPPONENT, true)]);
}

#[test]
fn two_empty_libraries_still_clash_and_nobody_wins() {
    let (mut g, mine, _) = game(&[], &[]);
    let (asked, clashed) = play(&mut g, mine);
    assert_eq!(asked, vec![]);
    assert_eq!(clashed, vec![(YOU, false), (OPPONENT, false)]);
}
