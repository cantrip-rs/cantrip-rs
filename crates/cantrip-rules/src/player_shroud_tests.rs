//! A player with shroud from a resolved effect (CR 702.18a; `EffectKind::PlayerShroud`): Gilded Light's "you gain shroud until end of
//! turn". No spell or ability can target the player, whoever controls it, their own included - judged as it is cast or activated and
//! again as it resolves (CR 608.2b) - and what has hexproof be ignored doesn't lift it. The other players are still targets, and it ends
//! with the turn. Over test cards played through the game's own priority.

use crate::{Game, Setup};
use cantrip_api::*;
use cantrip_mechanics::targets;

const P0: PlayerId = PlayerId(0);
const P1: PlayerId = PlayerId(1);

/// "You gain shroud until end of turn."
fn light(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_player_effect(item.controller, item.object, EffectKind::PlayerShroud, Duration::EndOfTurn);
    Ok(())
}
/// "Target player loses 1 life."
fn drain(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Player(p) = item.target(0) {
        g.lose_life(p, 1);
    }
    Ok(())
}

const fn instant(name: &'static str, color: Color, targets: &'static [TargetSpec], effect: Effect) -> CardDef {
    CardDef { name, colors: Some(ColorSet::of(color)), types: TypeSet::of(&[CardType::Instant]), spell: spell(targets, effect), ..CardDef::BLANK }
}
static LIGHT: CardDef = instant("Player Shroud Test Light", Color::Green, &[], light);
static DRAIN: CardDef = instant("Player Shroud Test Drain", Color::Blue, &[targets::PLAYER], drain);
/// A black artifact with "{T}: Target player loses 1 life."
static PINGER: CardDef = CardDef {
    name: "Player Shroud Test Pinger",
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[ability(cost("{T}"), drain, "{T}: Target player loses 1 life.").targets(&[targets::PLAYER])],
    ..CardDef::BLANK
};
/// "Your opponents and permanents they control with hexproof can be the targets of spells and abilities you control as though they
/// didn't have hexproof."
static BANE: CardDef = CardDef {
    name: "Player Shroud Test Bane",
    types: TypeSet::of(&[CardType::Enchantment]),
    targeting_rules: &[TargetingRule {
        kind: TargetingRuleKind::IgnoreHexproofForYou { players: true },
        applies: |q, source, subject| q.state().obj(subject).controller != q.state().obj(source).controller,
    }],
    ..CardDef::BLANK
};
static FILLER: CardDef = CardDef { name: "Player Shroud Test Filler", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

/// A game of two, each deck starting with `spells` (P0's, then P1's), which are in the opening hands.
fn game(spells: [&[&'static CardDef]; 2]) -> Game {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&LIGHT, &DRAIN, &PINGER, &BANE, &FILLER])));
    let filler = table.id_of(&FILLER);
    let deck = |spells: &[&'static CardDef]| {
        let mut d: Vec<CardId> = spells.iter().map(|&s| table.id_of(s)).collect();
        d.extend(std::iter::repeat_n(filler, 30));
        d
    };
    let mut g = Game::new(table, &Setup { decks: vec![deck(spells[0]), deck(spells[1])], ..Default::default() });
    g.verify = true;
    g
}

fn permanent(g: &mut Game, def: &'static CardDef, controller: PlayerId) -> ObjectId {
    let id = g.state.push_obj(Obj::new(g.cards.id_of(def), controller, Zone::BATTLEFIELD));
    g.state.zone_push(Zone::BATTLEFIELD, id);
    id
}

/// Runs the game, passing, until `stop` says the question asked is the one wanted.
fn until(g: &mut Game, stop: impl Fn(&Game, &Request) -> bool) -> Request {
    for _ in 0..400 {
        g.run();
        let request = g.pending().cloned().expect("a question");
        if stop(g, &request) {
            return request;
        }
        let answer = match &request.kind {
            RequestKind::Priority { .. } => Answer::Pass,
            RequestKind::DeclareAttackers { .. } => Answer::Attack(Vec::new()),
            RequestKind::DiscardToHandSize { count, hand } => Answer::Cards(hand.iter().copied().take(*count as usize).collect()),
            other => panic!("unexpected question {other:?}"),
        };
        g.answer(request.id, request.player, answer).unwrap();
    }
    panic!("the question never came");
}

/// `player`'s next priority in a main phase of turn `turn`.
fn priority(g: &mut Game, turn: u32, player: PlayerId) -> Request {
    until(g, |g, r| r.player == player && g.state.turn.number == turn && g.state.turn.step() == Step::PrecombatMain && matches!(r.kind, RequestKind::Priority { .. }))
}

/// The option to cast `spell`, or to activate an ability of `spell`'s permanent, in `ask`.
fn option<'a>(g: &Game, ask: &'a Request, kind: ActionKind, def: &'static CardDef) -> &'a ActionOption {
    let RequestKind::Priority { options } = &ask.kind else { panic!("not a priority") };
    let card = g.cards.id_of(def);
    options.iter().find(|o| o.kind == kind && o.source.is_some_and(|s| g.state.obj(s).card == card)).expect("offered")
}

/// The players `def`'s spell is offered to target at `player`'s priority `ask`.
fn spell_targets(g: &Game, ask: &Request, def: &'static CardDef) -> Vec<Target> {
    option(g, ask, ActionKind::CastSpell, def).target_candidates.clone()
}

/// `player` casts `def` at `ask`, targeting `targets`. Whether the game took the cast.
fn cast(g: &mut Game, ask: &Request, def: &'static CardDef, targets: &[Target]) -> bool {
    let mut action = Action::of(option(g, ask, ActionKind::CastSpell, def));
    action.targets = targets.to_vec();
    g.answer(ask.id, ask.player, Answer::Act(action)).is_ok()
}

fn resolve_all(g: &mut Game) {
    until(g, |g, r| g.state.stack.is_empty() && matches!(r.kind, RequestKind::Priority { .. }));
}

/// P0's Light has resolved on turn 1, each player holding a Drain; `permanents` were on the battlefield from the start.
fn shrouded(permanents: &[(&'static CardDef, PlayerId)]) -> Game {
    let mut g = game([&[&LIGHT, &DRAIN], &[&DRAIN]]);
    for &(def, controller) in permanents {
        permanent(&mut g, def, controller);
    }
    let ask = priority(&mut g, 1, P0);
    assert!(cast(&mut g, &ask, &LIGHT, &[]));
    resolve_all(&mut g);
    g
}

/// No spell can target the player, their own included, as it is offered or as it is cast; the other player is a target still.
#[test]
fn no_players_spell_can_target_the_player() {
    for caster in [P0, P1] {
        let mut g = shrouded(&[]);
        let ask = until(&mut g, |_, r| r.player == caster && matches!(r.kind, RequestKind::Priority { .. }));
        assert_eq!(spell_targets(&g, &ask, &DRAIN), vec![Target::Player(P1)]);
        assert!(!cast(&mut g, &ask, &DRAIN, &[Target::Player(P0)]), "a cast at P0 is refused");
        let ask = until(&mut g, |_, r| r.player == caster && matches!(r.kind, RequestKind::Priority { .. }));
        assert!(cast(&mut g, &ask, &DRAIN, &[Target::Player(P1)]));
        resolve_all(&mut g);
        assert_eq!((g.state.player(P0).life, g.state.player(P1).life), (20, 19));
    }
}

/// Nor can an ability, whoever controls it.
#[test]
fn no_players_ability_can_target_the_player() {
    for controller in [P0, P1] {
        let mut g = shrouded(&[(&PINGER, controller)]);
        let ask = until(&mut g, |_, r| r.player == controller && matches!(r.kind, RequestKind::Priority { .. }));
        assert_eq!(option(&g, &ask, ActionKind::ActivateAbility, &PINGER).target_candidates, vec![Target::Player(P1)]);
    }
}

/// What has hexproof be ignored says nothing of shroud.
#[test]
fn ignoring_hexproof_does_not_lift_it() {
    let mut g = shrouded(&[(&BANE, P1)]);
    let ask = until(&mut g, |_, r| r.player == P1 && matches!(r.kind, RequestKind::Priority { .. }));
    assert_eq!(spell_targets(&g, &ask, &DRAIN), vec![Target::Player(P1)]);
}

/// A spell cast at the player before the effect began has an illegal target as it resolves (CR 608.2b).
#[test]
fn a_spell_already_targeting_the_player_doesnt_resolve() {
    let mut g = game([&[&LIGHT], &[&DRAIN]]);
    let ask = until(&mut g, |g, r| r.player == P1 && g.state.turn.step() == Step::PrecombatMain && matches!(r.kind, RequestKind::Priority { .. }));
    assert!(cast(&mut g, &ask, &DRAIN, &[Target::Player(P0)]));
    let ask = until(&mut g, |_, r| r.player == P0 && matches!(r.kind, RequestKind::Priority { .. }));
    assert!(cast(&mut g, &ask, &LIGHT, &[]));
    resolve_all(&mut g);
    assert_eq!(g.state.player(P0).life, 20);
}

/// "Until end of turn": on the next turn the player is a target again.
#[test]
fn it_ends_with_the_turn() {
    let mut g = shrouded(&[]);
    let ask = priority(&mut g, 2, P1);
    assert!(cast(&mut g, &ask, &DRAIN, &[Target::Player(P0)]));
    resolve_all(&mut g);
    assert_eq!(g.state.player(P0).life, 19);
}
