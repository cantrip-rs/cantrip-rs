//! "As long as this creature is untapped, ... other players can't gain control of [noncreature artifacts you control]"
//! (Guardian Beast): `CardDef::control_bans` (CR 101.2: the "can't" wins over an effect that gives control, CR 613.1b). The
//! change of control is what is forbidden, judged on the game before it: a refused change doesn't happen, the permanent
//! stays with its controller, and `gain_control` says so; the effect that would have made it - resolved or static - waits and
//! applies once nothing forbids it. An artifact another player already controls is not protected, and control coming back
//! to the protecting player is allowed. An exchange one half of which can't happen doesn't happen at all (CR 701.12a). Over
//! test cards shaped like Guardian Beast.

use crate::{Cx, Game, Setup};
use cantrip_api::*;

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

/// "As long as this creature is untapped, other players can't gain control of noncreature artifacts you control."
fn guarded(q: &dyn Query, asker: &Asker, permanent: ObjectId, player: PlayerId) -> bool {
    let c = q.chars(permanent);
    !q.state().obj(asker.source).tapped
        && player != asker.controller
        && q.controller(permanent) == asker.controller
        && c.is(CardType::Artifact)
        && !c.is(CardType::Creature)
}

static GUARDIAN: CardDef = CardDef {
    name: "Ban Test Guardian",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(4),
    control_bans: &[guarded],
    ..CardDef::BLANK
};

static RELIC: CardDef = CardDef { name: "Ban Test Relic", types: TypeSet::of(&[CardType::Artifact]), ..CardDef::BLANK };

static AUTOMATON: CardDef = CardDef {
    name: "Ban Test Automaton",
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    ..CardDef::BLANK
};

fn enchanted(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    q.state().obj(source).attached_to == Some(affected)
}

/// "You control enchanted artifact."
static MIND: CardDef = CardDef {
    name: "Ban Test Mind",
    types: TypeSet::of(&[CardType::Enchantment]),
    subtypes: SubtypeSet::of(&[Subtype::Aura]),
    statics: &[control_changing(enchanted, "")],
    ..CardDef::BLANK
};

static THIEF: CardDef = CardDef { name: "Ban Test Thief", types: TypeSet::of(&[CardType::Sorcery]), ..CardDef::BLANK };

fn game() -> Game {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&GUARDIAN, &RELIC, &AUTOMATON, &MIND, &THIEF])));
    Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() })
}

/// `def` for `owner`: on the battlefield, or - the stealing spell, as it has resolved - in the graveyard.
fn put(g: &mut Game, def: &'static CardDef, owner: PlayerId) -> ObjectId {
    let zone = if std::ptr::eq(def, &THIEF) { Zone::graveyard(owner) } else { Zone::BATTLEFIELD };
    let id = g.state.push_obj(Obj::new(g.cards.id_of(def), owner, zone));
    let timestamp = g.state.timestamp();
    g.state.update_obj(id, |o| o.timestamp = timestamp);
    g.state.zone_push(zone, id);
    g.state.see_statics();
    id
}

fn cx(game: &mut Game) -> Cx<'_> {
    Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

fn controller(g: &Game, id: ObjectId) -> PlayerId {
    g.state.obj(id).controller
}

/// Taps or untaps the guardian, and settles control as the next event would (`ops::settle_at_once`).
fn tap(g: &mut Game, id: ObjectId, tapped: bool) {
    g.state.update_obj(id, |o| o.tapped = tapped);
    crate::ops::settle_at_once(&mut cx(g));
}

fn steal(g: &mut Game, thief: ObjectId, permanent: ObjectId, player: PlayerId, duration: Duration) -> bool {
    cantrip_api::Game::gain_control(&mut cx(g), thief, permanent, player, duration)
}

/// Ends every resolved control effect (as its duration would), and settles control.
fn end_steals(g: &mut Game) {
    g.state.effects_retain(|e| !matches!(e.kind, EffectKind::Control(_)));
    crate::ops::settle_at_once(&mut cx(g));
}

/// While the guardian is untapped, another player's steal of a noncreature artifact its controller controls doesn't happen,
/// and `gain_control` says so ("if you do", CR 608.2c); an artifact creature is not protected.
#[test]
fn a_steal_is_refused_while_the_guardian_is_untapped() {
    let mut g = game();
    put(&mut g, &GUARDIAN, YOU);
    let relic = put(&mut g, &RELIC, YOU);
    let automaton = put(&mut g, &AUTOMATON, YOU);
    let thief = put(&mut g, &THIEF, THEM);
    assert!(cantrip_api::Game::cant_gain_control(&cx(&mut g), THEM, relic));
    assert!(!cantrip_api::Game::cant_gain_control(&cx(&mut g), YOU, relic), "its own controller is no other player");
    assert!(!steal(&mut g, thief, relic, THEM, Duration::EndOfTurn), "the change can't happen (CR 101.2)");
    assert_eq!(controller(&g, relic), YOU);
    assert!(!g.log.iter().any(|r| matches!(r.event, Event::ControlChanged { .. })), "no control changed");
    assert!(steal(&mut g, thief, automaton, THEM, Duration::EndOfTurn), "an artifact creature is not protected");
    assert_eq!(controller(&g, automaton), THEM);
}

/// Stolen while the guardian is tapped, the artifact is the thief's; as the guardian untaps it is no artifact its controller
/// controls, so it stays the thief's. The steal ending gives it back: its controller gaining control is allowed.
#[test]
fn stolen_while_tapped_it_stays_stolen_and_comes_back_as_the_steal_ends() {
    let mut g = game();
    let guardian = put(&mut g, &GUARDIAN, YOU);
    let relic = put(&mut g, &RELIC, YOU);
    let thief = put(&mut g, &THIEF, THEM);
    tap(&mut g, guardian, true);
    assert!(steal(&mut g, thief, relic, THEM, Duration::EndOfTurn));
    tap(&mut g, guardian, false);
    assert_eq!(controller(&g, relic), THEM, "the thief's artifact is not protected");
    end_steals(&mut g);
    assert_eq!(controller(&g, relic), YOU, "control comes back to the guardian's controller");
}

/// A refused steal is not ended: the effect began, and it takes hold once the guardian becomes tapped (the reading
/// `static_rules::cant_gain_control` names); untapping the guardian later doesn't bring the artifact back.
#[test]
fn a_refused_steal_takes_hold_once_the_guardian_is_tapped() {
    let mut g = game();
    let guardian = put(&mut g, &GUARDIAN, YOU);
    let relic = put(&mut g, &RELIC, YOU);
    let thief = put(&mut g, &THIEF, THEM);
    assert!(!steal(&mut g, thief, relic, THEM, Duration::EndOfTurn));
    assert!(g.state.effects.iter().any(|e| e.kind == EffectKind::Control(THEM)), "the effect began");
    tap(&mut g, guardian, true);
    assert_eq!(controller(&g, relic), THEM);
    tap(&mut g, guardian, false);
    assert_eq!(controller(&g, relic), THEM);
}

/// A control-changing static ability (an Aura's "you control enchanted artifact", CR 613.1b) is held the same way while the
/// guardian is untapped, applies while it is tapped, and leaving gives the artifact back.
#[test]
fn a_static_control_effect_is_held_and_applies_once_nothing_forbids_it() {
    let mut g = game();
    let guardian = put(&mut g, &GUARDIAN, YOU);
    let relic = put(&mut g, &RELIC, YOU);
    let mind = put(&mut g, &MIND, THEM);
    g.state.update_obj(mind, |o| o.attached_to = Some(relic));
    crate::ops::settle_control(&mut cx(&mut g));
    assert_eq!(controller(&g, relic), YOU, "held (CR 101.2)");
    tap(&mut g, guardian, true);
    assert_eq!(controller(&g, relic), THEM);
    tap(&mut g, guardian, false);
    assert_eq!(controller(&g, relic), THEM);
    crate::ops::move_to(&mut cx(&mut g), mind, Zone::graveyard(THEM));
    assert_eq!(controller(&g, relic), YOU);
}

/// "If the entire exchange can't be completed, no part of the exchange occurs" (CR 701.12a): an exchange of the guarded
/// artifact for another player's doesn't happen, either half; with the guardian tapped it does.
#[test]
fn an_exchange_with_a_forbidden_half_does_not_happen() {
    let mut g = game();
    let guardian = put(&mut g, &GUARDIAN, YOU);
    let yours = put(&mut g, &RELIC, YOU);
    let theirs = put(&mut g, &RELIC, THEM);
    let thief = put(&mut g, &THIEF, THEM);
    for (first, second) in [(yours, theirs), (theirs, yours)] {
        assert!(!cantrip_api::Game::exchange_control(&mut cx(&mut g), thief, first, second), "either half judged");
    }
    assert_eq!((controller(&g, yours), controller(&g, theirs)), (YOU, THEM), "no part of it occurs");
    assert!(g.state.effects.is_empty(), "no effect began");
    tap(&mut g, guardian, true);
    assert!(cantrip_api::Game::exchange_control(&mut cx(&mut g), thief, yours, theirs));
    assert_eq!((controller(&g, yours), controller(&g, theirs)), (THEM, YOU));
}

/// The guardian's controller holding another player's artifact by an effect: the effect ending would give it back to its
/// owner, another player, so that change is held too (the reading `static_rules::cant_gain_control` names) until the
/// guardian is tapped.
#[test]
fn control_going_back_to_another_player_is_held() {
    let mut g = game();
    let guardian = put(&mut g, &GUARDIAN, YOU);
    let relic = put(&mut g, &RELIC, THEM);
    let thief = put(&mut g, &THIEF, YOU);
    assert!(steal(&mut g, thief, relic, YOU, Duration::EndOfTurn), "its owner's artifact is not protected");
    end_steals(&mut g);
    assert_eq!(controller(&g, relic), YOU, "the change back to its owner is held");
    tap(&mut g, guardian, true);
    assert_eq!(controller(&g, relic), THEM);
}

/// The protection is the guardian's controller's, whoever that is (CR 109.5): the guardian stolen, its new controller's
/// artifacts are protected and its old controller's are not. Taken together in one instruction with the artifact, the
/// guardian was its old controller's as the changes began: the artifact's change is held, then let go as the guardian is
/// another player's - both are the thief's once control is settled.
#[test]
fn the_protection_follows_the_guardians_controller() {
    let mut g = game();
    let guardian = put(&mut g, &GUARDIAN, YOU);
    let relic = put(&mut g, &RELIC, YOU);
    let theirs = put(&mut g, &RELIC, THEM);
    let thief = put(&mut g, &THIEF, THEM);
    assert!(steal(&mut g, thief, guardian, THEM, Duration::EndOfTurn), "the guardian itself is a creature");
    assert!(cantrip_api::Game::cant_gain_control(&cx(&mut g), YOU, theirs));
    assert!(steal(&mut g, thief, relic, THEM, Duration::EndOfTurn), "its old controller's artifact is not protected");

    let mut g = game();
    let guardian = put(&mut g, &GUARDIAN, YOU);
    let relic = put(&mut g, &RELIC, YOU);
    let thief = put(&mut g, &THIEF, THEM);
    let mut c = cx(&mut g);
    cantrip_api::Game::settle_once(&mut c, &mut |g| {
        g.gain_control(thief, guardian, THEM, Duration::EndOfTurn);
        g.gain_control(thief, relic, THEM, Duration::EndOfTurn);
    });
    assert_eq!((controller(&g, guardian), controller(&g, relic)), (THEM, THEM));
}

/// A rule of a permanent's static ability: none while the guardian has lost all its abilities (CR 613.1f), and none once its
/// controller has left the game (CR 800.4a).
#[test]
fn no_ban_without_its_abilities_or_its_controller() {
    let mut g = game();
    let guardian = put(&mut g, &GUARDIAN, YOU);
    let relic = put(&mut g, &RELIC, YOU);
    let timestamp = g.state.timestamp();
    g.state.effect_push(ContinuousEffect {
        source: guardian,
        controller: YOU,
        timestamp,
        affected: guardian,
        kind: EffectKind::LoseAllAbilities,
        duration: Duration::Indefinite,
        words: Words::NONE,
    });
    assert!(!cantrip_api::Game::cant_gain_control(&cx(&mut g), THEM, relic));

    let mut g = game();
    put(&mut g, &GUARDIAN, YOU);
    let relic = put(&mut g, &RELIC, YOU);
    g.state.update_player(YOU, |p| p.lost = true);
    assert!(!cantrip_api::Game::cant_gain_control(&cx(&mut g), THEM, relic));
}

/// Nothing is kept beside the game: a refused steal and its taking hold are the effect and the controller the journal already
/// undoes. Going back to before the guardian tapped gives the artifact back to its controller, the effect still waiting.
#[test]
fn undoing_restores_the_held_change() {
    let mut g = game();
    let guardian = put(&mut g, &GUARDIAN, YOU);
    let relic = put(&mut g, &RELIC, YOU);
    let thief = put(&mut g, &THIEF, THEM);
    assert!(!steal(&mut g, thief, relic, THEM, Duration::EndOfTurn));
    let mark = g.state.mark();
    tap(&mut g, guardian, true);
    assert_eq!(controller(&g, relic), THEM);
    g.state.rollback(mark);
    assert_eq!(controller(&g, relic), YOU);
    assert!(!g.state.obj(guardian).tapped);
    assert!(g.state.effects.iter().any(|e| e.kind == EffectKind::Control(THEM)));
}
