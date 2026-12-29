//! "Choose X. You may choose the same mode more than once." (CR 601.2b, 700.2d, `ModalDef::choose_x`): X is announced first and
//! exactly that many modes are chosen after it. Over a test card of Doomsday Confluence's shape.

use crate::{Game, Setup};
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);

fn gain_one(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    g.gain_life(item.controller, 1);
    Ok(())
}

/// Order matters to it: what the first mode gained before it is doubled.
fn double_life(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    let life = g.state().player(item.controller).life;
    g.gain_life(item.controller, life);
    Ok(())
}

fn they_lose_one(g: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> {
    g.lose_life(PlayerId(1), 1);
    Ok(())
}

static FILLER: CardDef = CardDef { name: "Choose X Test Filler", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

static MODES: ModalDef = modes(&[
    mode(gain_one, "You gain 1 life."),
    mode(double_life, "You gain life equal to your life total."),
    mode(they_lose_one, "Your opponent loses 1 life."),
])
.choose_x();

/// "{X}{X}{B}: Choose X. You may choose the same mode more than once."
static CONFLUENCE: CardDef = CardDef {
    name: "Choose X Test Confluence",
    cost: mana("{X}{X}{B}"),
    types: TypeSet::of(&[CardType::Sorcery]),
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODES),
    ..CardDef::BLANK
};

fn cast_it_free(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    let card = g.state().zone(Zone::hand(item.controller)).iter().copied().find(|&c| g.chars(c).name == CONFLUENCE.name).expect("in hand");
    assert!(g.cast_during_resolution(card, Some(ManaCost::ZERO))?, "it is cast with X 0 (CR 107.3b)");
    Ok(())
}

/// "Cast it without paying its mana cost."
static CASTER: CardDef = CardDef { name: "Choose X Test Caster", types: TypeSet::of(&[CardType::Sorcery]), spell: spell(&[], cast_it_free), ..CardDef::BLANK };

/// Your main phase with priority, the two cards in your hand and `mana` colorless and one black mana in your pool.
fn game(mana: usize) -> (Game, ObjectId, ObjectId) {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, &CONFLUENCE, &CASTER])));
    let deck = || vec![table.id_of(&FILLER); 20];
    let mut g = Game::new(table, &Setup { decks: vec![deck(), deck()], ..Default::default() });
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    g.state.update_turn(|t| {
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    g.state.frame_push(Frame::new(FrameKind::Priority));
    let mut put = |def: &'static CardDef| {
        let id = g.state.push_obj(Obj::new(table.id_of(def), YOU, Zone::hand(YOU)));
        g.state.zone_push(Zone::hand(YOU), id);
        id
    };
    let (confluence, caster) = (put(&CONFLUENCE), put(&CASTER));
    g.state.add_mana(YOU, Mana::B, 1, ObjectId(0), None, ManaLasts::Step, false);
    for _ in 0..mana {
        g.state.add_mana(YOU, Mana::C, 1, ObjectId(0), None, ManaLasts::Step, false);
    }
    (g, confluence, caster)
}

fn next(g: &mut Game) -> Request {
    g.run();
    g.pending().cloned().expect("a question")
}

fn lives(g: &Game) -> (i32, i32) {
    (g.state.player(YOU).life, g.state.player(PlayerId(1)).life)
}

/// Casts `card` with `x` announced, and gives back the question after it.
fn cast_with(g: &mut Game, card: ObjectId, x: u32) -> Request {
    let r = next(g);
    let RequestKind::Priority { options } = &r.kind else { panic!("expected priority, got {:?}", r.kind) };
    let cast = options.iter().find(|o| o.kind == ActionKind::CastSpell && o.source == Some(card)).expect("castable").clone();
    g.answer(r.id, r.player, Answer::Act(Action::of(&cast))).expect("a legal answer");
    let r = next(g);
    assert!(matches!(r.kind, RequestKind::PayCosts { announcing: true, .. }), "X is announced before the modes, got {:?}", r.kind);
    g.answer(r.id, r.player, Answer::Announce(x)).expect("X may be announced");
    next(g)
}

/// Pays and passes until the stack is empty.
fn finish(g: &mut Game) {
    for _ in 0..12 {
        let r = next(g);
        match &r.kind {
            RequestKind::PayCosts { options, .. } => {
                let pay = options.iter().find(|o| matches!(o.kind, ActionKind::ConfirmCasting | ActionKind::AssignMana)).expect("it pays").clone();
                g.answer(r.id, r.player, Answer::Act(Action::of(&pay))).expect("a legal answer");
            }
            _ if g.state.stack.is_empty() => return,
            _ => g.answer(r.id, r.player, Answer::Pass).unwrap_or_else(|e| panic!("{e:?} for {:?}", r.kind)),
        }
    }
    panic!("the stack never emptied");
}

/// X is announced, then exactly X modes are asked for: one fewer or one more is refused. They run in printed order, and X is paid
/// for twice.
#[test]
fn exactly_x_modes_are_chosen_after_x() {
    let (mut g, confluence, _) = game(6);
    let (you, them) = lives(&g);
    let r = cast_with(&mut g, confluence, 3);
    let RequestKind::ChooseModes { count, at_most, repeat, eligible, .. } = &r.kind else { panic!("expected the modes, got {:?}", r.kind) };
    assert_eq!((*count, (*at_most).max(*count), *repeat), (3, 3, true));
    assert_eq!(eligible, &[0, 1, 2]);
    for wrong in [vec![], vec![0, 1], vec![0, 0, 0, 0], vec![0, 1, 3]] {
        assert!(g.answer(r.id, r.player, Answer::Modes(wrong.clone())).is_err(), "{wrong:?} is refused");
    }
    g.answer(r.id, r.player, Answer::Modes(vec![2, 1, 0])).expect("three modes");
    finish(&mut g);
    assert_eq!(lives(&g), ((you + 1) * 2, them - 1), "in printed order, whichever order they were named in");
    assert_eq!(g.state.player(YOU).pool.total(), 0, "{{6}}{{B}} paid");
}

/// One mode chosen more often than the four bits of another repeating modal's count hold (15) runs that often, and the next
/// mode's count is its own.
#[test]
fn one_mode_may_be_chosen_more_than_fifteen_times() {
    let (mut g, confluence, _) = game(40);
    let (you, them) = lives(&g);
    let r = cast_with(&mut g, confluence, 20);
    let mut chosen = vec![0; 18];
    chosen.extend([2, 2]);
    g.answer(r.id, r.player, Answer::Modes(chosen)).expect("twenty modes");
    finish(&mut g);
    assert_eq!(lives(&g), (you + 18, them - 2));
}

/// With X 0 no mode is chosen and none is asked for; the spell is cast and does nothing. It is no dilemma (CR 700.17).
#[test]
fn x_0_asks_for_no_modes() {
    let (mut g, confluence, _) = game(0);
    let before = lives(&g);
    let r = cast_with(&mut g, confluence, 0);
    assert!(!matches!(r.kind, RequestKind::ChooseModes { .. }), "nothing to choose");
    finish(&mut g);
    assert_eq!(lives(&g), before);
    assert_eq!(g.state.zone(Zone::graveyard(YOU)).len(), 1, "it resolved to the graveyard");
    assert!(!g.log.iter().any(|r| matches!(r.event, Event::ModesChosen { .. })));
}

/// Cast without paying its mana cost, X is 0 (CR 107.3b) and it has no modes.
#[test]
fn cast_free_it_has_no_modes() {
    let (mut g, _, caster) = game(0);
    let before = lives(&g);
    let r = next(&mut g);
    let RequestKind::Priority { options } = &r.kind else { panic!("expected priority, got {:?}", r.kind) };
    let cast = options.iter().find(|o| o.kind == ActionKind::CastSpell && o.source == Some(caster)).expect("castable").clone();
    g.answer(r.id, r.player, Answer::Act(Action::of(&cast))).expect("a legal answer");
    finish(&mut g);
    assert_eq!(lives(&g), before);
    assert_eq!(g.state.zone(Zone::graveyard(YOU)).len(), 2, "both resolved");
}

/// No more modes than a mask counts can be announced (`ModalDef::most_times`).
#[test]
fn x_is_no_more_than_the_mask_counts() {
    let (mut g, confluence, _) = game(1);
    let r = next(&mut g);
    let RequestKind::Priority { options } = &r.kind else { panic!("expected priority, got {:?}", r.kind) };
    let cast = options.iter().find(|o| o.kind == ActionKind::CastSpell && o.source == Some(confluence)).expect("castable").clone();
    g.answer(r.id, r.player, Answer::Act(Action::of(&cast))).expect("a legal answer");
    let r = next(&mut g);
    assert!(g.answer(r.id, r.player, Answer::Announce(256)).is_err(), "256 is refused");
    g.answer(r.id, r.player, Answer::Announce(255)).expect("255 may be announced");
}

static X_ABILITY: CardDef = CardDef {
    name: "Choose X Test Ability",
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[ability(of_mana(mana("{X}")), no_effect, "{X}: Choose X.").modal(&MODES)],
    ..CardDef::BLANK
};

#[test]
#[should_panic(expected = "Choose X Test Ability: only a spell with {X} in its mana cost chooses X modes")]
fn an_ability_that_chooses_x_modes_is_refused() {
    let _ = CardTable::new([&X_ABILITY]);
}
