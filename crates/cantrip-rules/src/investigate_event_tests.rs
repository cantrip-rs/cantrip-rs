//! An investigation (CR 701.16a) is announced as `Event::Investigated` once it has been carried out, one for each, naming the player;
//! creating a Clue token by an effect that says so is none. Test-only cards: a permanent with one ability of each kind.

use crate::{Game, Setup};
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

fn both_investigate(g: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> {
    cantrip_mechanics::tokens::investigate_together(g, &[YOU, THEM])
}

fn creates_a_clue(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    cantrip_mechanics::tokens::create(g, item.controller, &cantrip_mechanics::tokens::CLUE, 1)?;
    Ok(())
}

static DETECTIVE: CardDef = CardDef {
    name: "Investigate Event Detective",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    abilities: &[
        ability(Cost::NONE, cantrip_mechanics::tokens::investigate_twice, "Investigate twice."),
        ability(Cost::NONE, both_investigate, "Each player investigates."),
        ability(Cost::NONE, creates_a_clue, "Create a Clue token."),
    ],
    ..CardDef::BLANK
};
static FILLER: CardDef = CardDef { name: "Investigate Event Filler", types: TypeSet::of(&[CardType::Sorcery]), cost: mana("{2}"), ..CardDef::BLANK };

/// Resolves the detective's ability `index` at your first main phase; the events recorded meanwhile.
fn activate(index: usize) -> Vec<Event> {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&DETECTIVE, &FILLER, &cantrip_mechanics::tokens::CLUE])));
    let filler = table.id_of(&FILLER);
    let mut g = Game::new(table, &Setup { decks: vec![vec![filler; 20], vec![filler; 20]], ..Default::default() });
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
    let mut obj = Obj::new(g.cards.id_of(&DETECTIVE), YOU, Zone::BATTLEFIELD);
    obj.timestamp = g.state.timestamp();
    let source = g.state.push_obj(obj);
    g.state.zone_push(Zone::BATTLEFIELD, source);

    let start = g.log.len();
    g.run();
    let r = g.pending().cloned().expect("a question");
    let RequestKind::Priority { options } = &r.kind else { panic!("unexpected {:?}", r.kind) };
    let option = options.iter().filter(|o| o.kind == ActionKind::ActivateAbility && o.source == Some(source)).nth(index).expect("the ability is offered");
    g.answer(r.id, r.player, Answer::Act(Action::of(option))).unwrap();
    for _ in 0..2 {
        g.run();
        let r = g.pending().cloned().expect("a question");
        g.answer(r.id, r.player, Answer::Pass).unwrap();
    }
    g.run();
    assert!(g.state.stack.is_empty(), "the ability has resolved");
    g.log[start..].iter().map(|r| r.event).collect()
}

/// The Clues made and the investigations announced, in the order they happened: `None` for a token that entered.
fn story(events: &[Event]) -> Vec<Option<PlayerId>> {
    events
        .iter()
        .filter_map(|e| match *e {
            Event::ZoneChange { to, .. } if to.is(ZoneKind::Battlefield) => Some(None),
            Event::Investigated { player } => Some(Some(player)),
            _ => None,
        })
        .collect()
}

#[test]
fn each_investigation_is_announced_after_its_clue() {
    let events = activate(0);
    assert_eq!(story(&events), vec![None, Some(YOU), None, Some(YOU)], "{events:?}");
}

#[test]
fn players_investigating_together_make_their_clues_before_either_is_announced() {
    let events = activate(1);
    assert_eq!(story(&events), vec![None, None, Some(YOU), Some(THEM)], "{events:?}");
}

#[test]
fn creating_a_clue_is_not_investigating() {
    let events = activate(2);
    assert_eq!(story(&events), vec![None], "{events:?}");
}
