//! What reads who the monarch is, over test cards: a control-changing static ability that names its player
//! (`StaticDef::gives_to`, Fealty to the Realm's "the monarch controls enchanted creature", CR 613.1b, 726.5), and a player
//! who can't become the monarch (`EffectKind::CantBecomeMonarch`, Jared Carthalion, True Heir, CR 101.2, 726.4).

use crate::{Cx, Game, Setup};
use cantrip_api::*;

const P1: PlayerId = PlayerId(0);
const P2: PlayerId = PlayerId(1);
const P3: PlayerId = PlayerId(2);

static BEAR: CardDef =
    CardDef { name: "Monarch Test Bear", types: TypeSet::of(&[CardType::Creature]), power: Some(2), toughness: Some(2), ..CardDef::BLANK };

fn enchanted(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    q.state().obj(source).attached_to == Some(affected)
}

fn the_monarch(q: &dyn LayerQuery, _: ObjectId) -> Option<PlayerId> {
    let s = q.state();
    s.seats().find(|&p| s.player(p).monarch)
}

/// "The monarch controls enchanted creature."
static FEALTY: CardDef = CardDef {
    name: "Monarch Test Fealty",
    types: TypeSet::of(&[CardType::Enchantment]),
    subtypes: SubtypeSet::of(&[Subtype::Aura]),
    statics: &[control_given_to(enchanted, the_monarch, "")],
    ..CardDef::BLANK
};

/// Three players, with P1's Bear under P2's Fealty, and P2's second Bear beside it.
fn scene() -> (Game, ObjectId, ObjectId, ObjectId) {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&BEAR, &FEALTY])));
    let mut game = Game::new(table, &Setup { decks: vec![vec![table.id_of(&BEAR); 10]; 3], ..Default::default() });
    let bear = put(&mut game, &BEAR, P1);
    let fealty = put(&mut game, &FEALTY, P2);
    let other = put(&mut game, &BEAR, P2);
    game.state.update_obj(fealty, |o| o.attached_to = Some(bear));
    crate::ops::settle_control(&mut cx(&mut game));
    (game, bear, fealty, other)
}

fn put(g: &mut Game, def: &'static CardDef, owner: PlayerId) -> ObjectId {
    let id = g.state.push_obj(Obj::new(g.cards.id_of(def), owner, Zone::BATTLEFIELD));
    let timestamp = g.state.timestamp();
    g.state.update_obj(id, |o| o.timestamp = timestamp);
    g.state.zone_push(Zone::BATTLEFIELD, id);
    g.state.see_statics();
    id
}

fn cx(game: &mut Game) -> Cx<'_> {
    Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

fn crown(g: &mut Game, player: PlayerId) {
    crate::designations::become_monarch(&mut cx(g), player);
}

fn monarch(g: &Game) -> Option<PlayerId> {
    g.state.seats().find(|&p| g.state.player(p).monarch)
}

fn controller(g: &Game, id: ObjectId) -> PlayerId {
    g.state.obj(id).controller
}

/// With no monarch the ability changes nothing (CR 726.5); then control goes to the monarch, whoever controls the Aura, and
/// moves on as the crown does. The Aura leaving gives the creature back to its owner.
#[test]
fn control_follows_the_player_the_ability_names() {
    let (mut g, bear, fealty, other) = scene();
    assert_eq!(controller(&g, bear), P1, "no monarch: the ability does nothing");
    crown(&mut g, P3);
    assert_eq!(controller(&g, bear), P3, "the monarch, not the Aura's controller");
    assert_eq!(controller(&g, other), P2, "only what it affects");
    crown(&mut g, P2);
    assert_eq!(controller(&g, bear), P2);
    crate::ops::move_to(&mut cx(&mut g), fealty, Zone::graveyard(P2));
    assert_eq!(controller(&g, bear), P1);
}

/// It applies at its source's timestamp, not at the crown's (CR 613.7a): a later control effect goes on winning as the
/// monarch changes, and once it ends the creature is the monarch's of that moment.
#[test]
fn a_later_control_effect_outlasts_a_change_of_monarch() {
    let (mut g, bear, _, other) = scene();
    crown(&mut g, P2);
    assert!(cantrip_api::Game::gain_control(&mut cx(&mut g), other, bear, P1, Duration::EndOfTurn));
    crown(&mut g, P3);
    assert_eq!(controller(&g, bear), P1);
    g.state.effects_retain(|e| !matches!(e.kind, EffectKind::Control(_)));
    crate::ops::settle_control(&mut cx(&mut g));
    assert_eq!(controller(&g, bear), P3);
}

/// The monarch leaving the game hands on the crown, and the creature with it (CR 726.4).
#[test]
fn control_goes_to_the_heir_as_the_monarch_leaves() {
    let (mut g, bear, ..) = scene();
    crown(&mut g, P3);
    g.state.turn.active = P2;
    crate::ops::concede(&mut cx(&mut g), P3);
    assert_eq!((monarch(&g), controller(&g, bear)), (Some(P2), P2));
}

/// A player who can't become the monarch doesn't, and whoever is it stays it; another player can; and the effect ended,
/// they can again (CR 101.2).
#[test]
fn a_player_who_cant_become_the_monarch_does_not() {
    let (mut g, _, fealty, _) = scene();
    crown(&mut g, P2);
    cantrip_api::Game::add_player_effect(&mut cx(&mut g), P1, fealty, EffectKind::CantBecomeMonarch(P1), Duration::EndOfTurn);
    crown(&mut g, P1);
    assert_eq!(monarch(&g), Some(P2), "the current monarch stays the monarch");
    crown(&mut g, P3);
    assert_eq!(monarch(&g), Some(P3), "the effect is about one player");
    g.state.effects_retain(|_| false);
    crown(&mut g, P1);
    assert_eq!(monarch(&g), Some(P1));
}

/// The effect takes nothing from a player who is the monarch already.
#[test]
fn a_monarch_who_cant_become_the_monarch_stays_it() {
    let (mut g, _, fealty, _) = scene();
    crown(&mut g, P1);
    cantrip_api::Game::add_player_effect(&mut cx(&mut g), P1, fealty, EffectKind::CantBecomeMonarch(P1), Duration::EndOfTurn);
    assert_eq!(monarch(&g), Some(P1));
}

/// "The next player in turn order who can become the monarch" (CR 726.4): the active player who can't is passed over, and
/// with no one left who can there is no monarch.
#[test]
fn a_leaving_monarch_passes_over_a_player_who_cant_become_it() {
    let leave = |barred: &[PlayerId]| {
        let (mut g, _, fealty, _) = scene();
        crown(&mut g, P3);
        for &p in barred {
            cantrip_api::Game::add_player_effect(&mut cx(&mut g), p, fealty, EffectKind::CantBecomeMonarch(p), Duration::EndOfTurn);
        }
        g.state.turn.active = P1;
        crate::ops::concede(&mut cx(&mut g), P3);
        monarch(&g)
    };
    assert_eq!(leave(&[]), Some(P1), "the active player");
    assert_eq!(leave(&[P1]), Some(P2), "the next player who can");
    assert_eq!(leave(&[P1, P2]), None);
}
