//! "An opponent chooses one -" (CR 700.2e, `ModalDef::opponent_chooses`): the controller decides which opponent, that opponent chooses
//! the mode, and its target slots ask about them. And "reorder your graveyard at random" (`ops::reorder_graveyard_at_random`).
use crate::{Cx, Game, Setup};
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);
const SECOND: PlayerId = PlayerId(1);
const THIRD: PlayerId = PlayerId(2);

static STONE: CardDef = CardDef { name: "Opponent Modes Test Stone", types: TypeSet::of(&[CardType::Artifact]), ..CardDef::BLANK };
static ORDERED: CardDef = CardDef { name: "Opponent Modes Test Ordered", reads_graveyard_order: true, ..STONE };

fn that_players_permanent(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if q.obj(id).zone.is(ZoneKind::Battlefield) && Some(q.obj(id).controller) == q.slot_opponent())
}

fn nothing(_: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> {
    Ok(())
}

/// {0} sorcery: "An opponent chooses one - Nothing; or up to one target permanent that player controls."
static SPELL: CardDef = CardDef {
    name: "Opponent Modes Test Spell",
    has_cost: true,
    types: TypeSet::of(&[CardType::Sorcery]),
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODES),
    ..CardDef::BLANK
};
static MODES: ModalDef = modes(&[
    mode(nothing, "Nothing happens."),
    mode(nothing, "Choose up to one target permanent that player controls.").targets(&[target(that_players_permanent).between(0, 1)]),
])
.an_opponent_chooses();

/// "{0}: An opponent chooses one -", with the spell's modes.
static ENGINE: CardDef = CardDef { name: "Opponent Modes Test Engine", abilities: &[modal_ability(Cost::mana(mana("{0}")), &MODES, "An opponent chooses one.")], ..STONE };

/// Your main phase of a game of `players` where each has a permanent, the spell in your hand and `graveyard` in your graveyard.
fn game(players: usize, graveyard: &[&'static CardDef], seed: u64) -> (Game, ObjectId, Vec<ObjectId>) {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&STONE, &ORDERED, &SPELL, &ENGINE])));
    let mut g = Game::new(table, &Setup { decks: vec![vec![table.id_of(&STONE); 20]; players], seed, ..Default::default() });
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    g.state.update_turn(|t| {
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    g.state.frame_push(Frame::new(FrameKind::Priority));
    let mut put = |def: &'static CardDef, owner: PlayerId, zone: Zone| {
        let id = g.state.push_obj(Obj::new(table.id_of(def), owner, zone));
        g.state.zone_push(zone, id);
        id
    };
    let stones = (0..players).map(|p| put(&STONE, PlayerId(p as u8), Zone::BATTLEFIELD)).collect();
    for def in graveyard {
        put(def, YOU, Zone::graveyard(YOU));
    }
    let card = put(&SPELL, YOU, Zone::hand(YOU));
    (g, card, stones)
}

fn asked(g: &mut Game) -> Request {
    g.run();
    g.pending().cloned().expect("a question")
}

/// The first question after you begin to cast the spell, or to activate the ability of the permanent, `card`.
fn cast(g: &mut Game, card: ObjectId) -> Request {
    let r = asked(g);
    let RequestKind::Priority { options } = &r.kind else { panic!("unexpected {:?}", r.kind) };
    let option = options.iter().find(|o| o.source == Some(card)).expect("it is offered");
    g.answer(r.id, r.player, Answer::Act(Action::of(option))).unwrap();
    asked(g)
}

#[test]
fn the_opponent_its_controller_decides_on_chooses_the_mode_and_its_targets_are_theirs() {
    let (mut g, card, stones) = game(3, &[], 1);
    let r = cast(&mut g, card);
    let RequestKind::ChoosePlayer { candidates, .. } = &r.kind else { panic!("unexpected {:?}", r.kind) };
    assert_eq!((r.player, &candidates[..]), (YOU, &[SECOND, THIRD][..]));
    g.answer(r.id, YOU, Answer::Player(THIRD)).unwrap();
    let r = asked(&mut g);
    assert!(matches!(r.kind, RequestKind::ChooseModes { .. }), "{:?}", r.kind);
    assert!(!r.may_cancel, "the opponent can't take back the spell");
    assert_eq!(r.player, THIRD);
    g.answer(r.id, THIRD, Answer::Modes(vec![1])).unwrap();
    let r = asked(&mut g);
    assert_eq!(r.player, YOU, "the controller chooses the targets (CR 601.2c)");
    assert!(g.answer(r.id, YOU, Answer::Targets(vec![Target::Object(stones[1])])).is_err(), "the second player isn't that player");
    g.answer(r.id, YOU, Answer::Targets(vec![Target::Object(stones[2])])).unwrap();
    asked(&mut g);
    assert_eq!(g.state.stack.last().expect("the spell").opponent_choosing, Some(THIRD));
}

/// CR 602.2b: the modes of an activated ability are chosen as a spell's are.
#[test]
fn an_activated_abilitys_modes_are_chosen_by_the_opponent_too() {
    let (mut g, _, stones) = game(3, &[], 1);
    let engine = g.state.push_obj(Obj::new(g.cards.id_of(&ENGINE), YOU, Zone::BATTLEFIELD));
    g.state.zone_push(Zone::BATTLEFIELD, engine);
    let r = cast(&mut g, engine);
    assert!(matches!(r.kind, RequestKind::ChoosePlayer { .. }), "{:?}", r.kind);
    g.answer(r.id, YOU, Answer::Player(THIRD)).unwrap();
    let r = asked(&mut g);
    assert!(matches!(r.kind, RequestKind::ChooseModes { .. }), "{:?}", r.kind);
    assert_eq!((r.player, r.may_cancel), (THIRD, false));
    g.answer(r.id, THIRD, Answer::Modes(vec![1])).unwrap();
    let r = asked(&mut g);
    assert!(g.answer(r.id, YOU, Answer::Targets(vec![Target::Object(stones[1])])).is_err(), "the second player isn't that player");
    g.answer(r.id, YOU, Answer::Targets(vec![Target::Object(stones[2])])).unwrap();
    asked(&mut g);
    let item = g.state.stack.last().expect("the ability");
    assert_eq!((item.opponent_choosing, item.modes), (Some(THIRD), 0b10));
}

#[test]
fn the_only_opponent_chooses_the_mode_with_no_question_who_does() {
    let (mut g, card, _) = game(2, &[], 1);
    let r = cast(&mut g, card);
    assert!(matches!(r.kind, RequestKind::ChooseModes { .. }), "{:?}", r.kind);
    assert_eq!(r.player, SECOND);
}

/// Your graveyard before and after it is reordered at random.
fn reordered(graveyard: &[&'static CardDef], seed: u64) -> (Vec<ObjectId>, Vec<ObjectId>) {
    let (mut g, ..) = game(2, graveyard, seed);
    let before = g.state.zone(Zone::graveyard(YOU)).to_vec();
    let cx = &mut Cx { g: &mut g, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
    crate::ops::reorder_graveyard_at_random(cx, YOU);
    (before, g.state.zone(Zone::graveyard(YOU)).to_vec())
}

#[test]
fn a_graveyard_reordered_at_random_keeps_its_objects_in_an_order_that_varies() {
    let mut orders = Vec::new();
    for seed in 0..20 {
        let (before, after) = reordered(&[&ORDERED, &STONE, &STONE, &STONE], seed);
        let mut sorted = after.clone();
        sorted.sort();
        assert_eq!(sorted, before, "the same objects");
        orders.push(after);
    }
    orders.sort();
    orders.dedup();
    assert!(orders.len() > 5, "{orders:?}");
    // Nothing reads the order: it is left alone.
    let (before, after) = reordered(&[&STONE; 4], 1);
    assert_eq!(before, after);
}
