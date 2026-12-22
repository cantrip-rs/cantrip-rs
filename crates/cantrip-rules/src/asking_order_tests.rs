//! What happens to several players' things at one time is asked about the active player's first, then each other player's in
//! turn order (CR 101.4, 616.1), whatever order the event lists them in, and what is one player's in the order listed
//! (`replace::in_turn_order`). Three players, the second of them active: the turn order is the second, the third, the first.

use super::*;
use crate::Game as RulesGame;
use cantrip_state::{Frame, FrameKind, Request};

const FIRST: PlayerId = PlayerId(0);
const ACTIVE: PlayerId = PlayerId(1);
const THIRD: PlayerId = PlayerId(2);
const IN_TURN: [PlayerId; 3] = [ACTIVE, THIRD, FIRST];

fn damage(_: &dyn Query, _: &Asker, p: &Proposal) -> bool {
    matches!(p, Proposal::Damage(_))
}
fn twice_the_damage(_: &dyn Query, _: &Asker, p: &mut Proposal) {
    if let Proposal::Damage(d) = p {
        d.amount *= 2;
    }
}
fn one_more_damage(_: &dyn Query, _: &Asker, p: &mut Proposal) {
    if let Proposal::Damage(d) = p {
        d.amount += 1;
    }
}
fn mills(_: &dyn Query, _: &Asker, p: &Proposal) -> bool {
    matches!(p, Proposal::Mill(_))
}
fn mills_twice(_: &dyn Query, _: &Asker, p: &mut Proposal) {
    if let Proposal::Mill(m) = p {
        m.count *= 2;
    }
}
fn mills_one_more(_: &dyn Query, _: &Asker, p: &mut Proposal) {
    if let Proposal::Mill(m) = p {
        m.count += 1;
    }
}
fn would_be_binned(_: &dyn Query, _: &Asker, p: &Proposal) -> bool {
    matches!(p, Proposal::ZoneChange(z) if z.to.is(ZoneKind::Graveyard))
}
fn exiled(q: &dyn Query, _: &Asker, p: &mut Proposal) {
    if let Proposal::ZoneChange(z) = p {
        z.to = Zone::exile(q.obj(z.object).owner);
    }
}
fn to_hand(q: &dyn Query, _: &Asker, p: &mut Proposal) {
    if let Proposal::ZoneChange(z) = p {
        z.to = Zone::hand(q.obj(z.object).owner);
    }
}
fn damage_to_a_creature(_: &dyn Query, _: &Asker, _: ObjectId, p: &Proposal) -> bool {
    matches!(p, Proposal::Damage(d) if d.target.object().is_some())
}
fn no_damage(_: &dyn Query, _: &Asker, _: ObjectId, p: &mut Proposal) {
    if let Proposal::Damage(d) = p {
        d.amount = 0;
    }
}
fn all_damage(_: &dyn Query, _: &Asker, _: ObjectId, _: &DamageEvent) -> bool {
    true
}
fn chooses_a_color(g: &mut dyn cantrip_api::Game, entering: &mut Entering) -> Result<(), Suspend> {
    g.ask(entering.controller, RequestKind::May { source: entering.object, purpose: Purpose::Ask(&MAY) })?;
    Ok(())
}

static MAY: Question = Question::new("Asking order", "do it?", "", "Do it", "Don't");

static CREATURE: CardDef =
    CardDef { name: "Asking order creature", types: TypeSet::of(&[CardType::Creature]), power: Some(1), toughness: Some(9), ..CardDef::BLANK };
/// Two effects over every player's damage, mills and graveyard-bound cards, whose order can matter.
static ONE: CardDef = CardDef {
    name: "Asking order one",
    types: TypeSet::of(&[CardType::Enchantment]),
    replacements: &[
        replacement(ReplacementKind::Damage, damage, twice_the_damage, "twice the damage"),
        replacement(ReplacementKind::Mill, mills, mills_twice, "twice as many"),
        replacement(ReplacementKind::ZoneChange, would_be_binned, exiled, "exiled"),
    ],
    ..CardDef::BLANK
};
static OTHER: CardDef = CardDef {
    name: "Asking order other",
    types: TypeSet::of(&[CardType::Enchantment]),
    replacements: &[
        replacement(ReplacementKind::Damage, damage, one_more_damage, "one more damage"),
        replacement(ReplacementKind::Mill, mills, mills_one_more, "one more"),
        replacement(ReplacementKind::ZoneChange, would_be_binned, to_hand, "to hand"),
    ],
    ..CardDef::BLANK
};
static LASTING: CardDef = CardDef {
    name: "Asking order lasting",
    granted_replacements: &[granted_replacement(ReplacementKind::Damage, damage_to_a_creature, no_damage, "no damage").optional(&MAY), granted_replacement(ReplacementKind::Damage, damage_to_a_creature, no_damage, "no damage")],
    granted_preventions: &[GrantedPreventionDef { hint: "prevent the next damage", damage: "damage", of_it: None, applies: all_damage, portion: None, then: None, gain_prevented: false, text: "" }],
    ..CardDef::BLANK
};
/// What it enters as is chosen in the second step of an entry, and in the first (CR 616.1e, 616.1c).
static SECOND_STEP: CardDef = CardDef { name: "Asking order second step", types: TypeSet::of(&[CardType::Creature]), power: Some(1), toughness: Some(1), enters: Some(chooses_a_color), ..CardDef::BLANK };
static FIRST_STEP: CardDef = CardDef { name: "Asking order first step", types: TypeSet::of(&[CardType::Creature]), power: Some(1), toughness: Some(1), enters_as_copy: Some(chooses_a_color), ..CardDef::BLANK };

fn game(effects: &[&'static CardDef]) -> RulesGame {
    let cards = Box::leak(Box::new(CardTable::new([&CREATURE, &ONE, &OTHER, &LASTING, &SECOND_STEP, &FIRST_STEP])));
    let deck = vec![cards.id_of(&CREATURE); 20];
    let mut game = RulesGame::new(cards, &crate::Setup { decks: vec![deck; 3], ..Default::default() });
    game.state.update_turn(|t| {
        t.number = 1;
        t.active = ACTIVE;
    });
    game.state.frame_push(Frame::new(FrameKind::Settle));
    for &def in effects {
        put(&mut game, def, FIRST, Zone::BATTLEFIELD);
    }
    game
}

fn put(game: &mut RulesGame, def: &'static CardDef, owner: PlayerId, zone: Zone) -> ObjectId {
    let id = game.state.push_obj(Obj::new(game.cards.id_of(def), owner, zone));
    game.state.zone_push(zone, id);
    id
}

/// Every question of `event`, each answered with the first thing it offers.
fn questions(game: &RulesGame, event: impl Fn(&mut Cx)) -> Vec<Request> {
    let mut asked: Vec<Request> = Vec::new();
    loop {
        let mut run = game.clone();
        let frame = run.state.agenda.len() - 1;
        let answers = asked.iter().map(|r| {
            let answer = match &r.kind {
                RequestKind::ChooseReplacement { .. } => Answer::Index(0),
                RequestKind::ChooseCards { cards, .. } => Answer::Cards(vec![cards[0]]),
                RequestKind::May { .. } => Answer::Yes,
                other => panic!("{other:?}"),
            };
            (Some(r.player), answer)
        }).collect();
        run.state.update_frame(frame, |f| f.answers = answers);
        event(&mut Cx { g: &mut run, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None });
        match run.pending() {
            Some(request) => asked.push(request.clone()),
            None => return asked,
        }
        assert!(asked.len() < 20, "{asked:?}");
    }
}

fn players(asked: &[Request]) -> Vec<PlayerId> {
    asked.iter().map(|r| r.player).collect()
}

/// A creature of each player, in seat order, which is not turn order.
fn creatures(game: &mut RulesGame) -> Vec<ObjectId> {
    [FIRST, ACTIVE, THIRD].map(|p| put(game, &CREATURE, p, Zone::BATTLEFIELD)).to_vec()
}

#[test]
fn the_order_is_nothing_where_there_is_none_to_make_and_keeps_a_players_own() {
    let mut game = game(&[]);
    let cx = Cx { g: &mut game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
    let order = |players: &[PlayerId]| replace::in_turn_order(&cx, players.iter().copied());
    assert_eq!(order(&[FIRST, FIRST, FIRST]), None);
    assert_eq!(order(&[ACTIVE, ACTIVE, THIRD, FIRST]), None);
    assert_eq!(order(&[FIRST, THIRD, ACTIVE, THIRD, ACTIVE]), Some(vec![2, 4, 1, 3, 0]));
}

#[test]
fn damage_to_players_and_their_permanents_is_ordered_in_turn_order() {
    let mut game = game(&[&ONE, &OTHER]);
    let source = put(&mut game, &CREATURE, FIRST, Zone::BATTLEFIELD);
    let theirs = creatures(&mut game);
    let mut hits = vec![(source, Target::Player(FIRST), 1)];
    hits.extend(theirs.iter().map(|&id| (source, Target::Object(id), 1)));
    hits.push((source, Target::Player(ACTIVE), 1));
    let asked = questions(&game, |cx| { damage_together(cx, &hits); });
    assert_eq!(players(&asked), [ACTIVE, ACTIVE, THIRD, FIRST, FIRST]);
    // The active player's own stay in the order listed: the creature, then the player.
    let about: Vec<Target> = asked.iter().map(|r| match &r.kind {
        RequestKind::ChooseReplacement { damage: Some(d), .. } => d.to,
        other => panic!("{other:?}"),
    }).collect();
    assert_eq!(about[..2], [Target::Object(theirs[1]), Target::Player(ACTIVE)]);
}

/// The active player's "you may" about another player's creature comes before the third player's about their own.
#[test]
fn who_may_take_an_effect_on_damage_is_asked_in_their_own_turn() {
    let mut game = game(&[]);
    let (first, third) = (put(&mut game, &CREATURE, FIRST, Zone::BATTLEFIELD), put(&mut game, &CREATURE, THIRD, Zone::BATTLEFIELD));
    let card = game.cards.id_of(&LASTING);
    for (timestamp, controller) in [(1, THIRD), (2, ACTIVE)] {
        game.state.effect_push(ContinuousEffect {
            source: first, affected: first, controller, timestamp, duration: Duration::EndOfTurn, words: Words::NONE,
            kind: EffectKind::Replacement { card, index: 0, value: 0, into: Target::None, to: Target::Object(if controller == ACTIVE { first } else { third }) },
        });
    }
    // The third player's creature comes first in turn order, its effect the third player's; the first player's, the active's.
    let asked = questions(&game, |cx| { damage_together(cx, &[(first, Target::Object(first), 1), (first, Target::Object(third), 1)]); });
    assert_eq!(players(&asked), [ACTIVE, THIRD]);
}

/// Which damage a shield prevents first (CR 615.7) is one of the choices a player makes in their turn, after the active
/// player has ordered the effects on their own damage.
#[test]
fn a_shields_sources_are_chosen_after_an_earlier_players_replacements() {
    let mut game = game(&[&ONE, &OTHER]);
    let sources = [0; 2].map(|_| put(&mut game, &CREATURE, FIRST, Zone::BATTLEFIELD));
    let card = game.cards.id_of(&LASTING);
    game.state.effect_push(ContinuousEffect {
        source: sources[0], affected: sources[0], controller: FIRST, timestamp: 1, duration: Duration::EndOfTurn, words: Words::NONE,
        kind: EffectKind::Prevention { card, index: 0, to: Target::Player(FIRST), shield: Shield::Next(1) },
    });
    let hits = [(sources[0], Target::Player(FIRST), 3), (sources[1], Target::Player(FIRST), 3), (sources[0], Target::Player(ACTIVE), 3)];
    let asked = questions(&game, |cx| { damage_together(cx, &hits); });
    assert_eq!(asked[0].player, ACTIVE);
    assert!(matches!(asked[1], Request { player: FIRST, kind: RequestKind::ChooseCards { .. }, .. }), "{asked:?}");
    assert!(asked[1..].iter().all(|r| r.player == FIRST));
    assert_eq!(asked.iter().filter(|r| matches!(r.kind, RequestKind::ChooseCards { .. })).count(), 1, "asked once");
}

/// An effect that asks nobody, on other damage dealt what is a player's, brings no choice of their shields' ahead of their turn.
#[test]
fn a_shields_sources_wait_for_an_earlier_players_choice_whatever_else_applies_to_its_players_damage() {
    let mut game = game(&[]);
    let sources = [0; 2].map(|_| put(&mut game, &CREATURE, FIRST, Zone::BATTLEFIELD));
    let (theirs, actives) = (put(&mut game, &CREATURE, FIRST, Zone::BATTLEFIELD), put(&mut game, &CREATURE, ACTIVE, Zone::BATTLEFIELD));
    let card = game.cards.id_of(&LASTING);
    let effects = [
        (FIRST, EffectKind::Prevention { card, index: 0, to: Target::Player(FIRST), shield: Shield::Next(1) }),
        (FIRST, EffectKind::Replacement { card, index: 1, value: 0, into: Target::None, to: Target::Object(theirs) }),
        (ACTIVE, EffectKind::Replacement { card, index: 0, value: 0, into: Target::None, to: Target::Object(actives) }),
    ];
    for (timestamp, (controller, kind)) in (1..).zip(effects) {
        game.state.effect_push(ContinuousEffect { source: sources[0], affected: sources[0], controller, timestamp, duration: Duration::EndOfTurn, words: Words::NONE, kind });
    }
    let hits = [
        (sources[0], Target::Object(theirs), 3),
        (sources[0], Target::Player(FIRST), 3),
        (sources[1], Target::Player(FIRST), 3),
        (sources[0], Target::Object(actives), 3),
    ];
    let asked = questions(&game, |cx| { damage_together(cx, &hits); });
    assert!(matches!(asked[..], [Request { player: ACTIVE, kind: RequestKind::May { .. }, .. }, Request { player: FIRST, kind: RequestKind::ChooseCards { .. }, .. }]), "{asked:?}");
}

#[test]
fn permanents_leaving_together_are_ordered_in_turn_order_and_move_as_listed() {
    let mut game = game(&[&ONE, &OTHER]);
    let theirs = creatures(&mut game);
    let moves: Vec<Moving> = theirs.iter().map(|&id| Moving::to(id, Zone::graveyard(game.state.obj(id).owner))).collect();
    assert_eq!(players(&questions(&game, |cx| { move_together(cx, &moves, ZoneReason::Destroy); })), IN_TURN);
    let frame = game.state.agenda.len() - 1;
    let new = move_together(&mut Cx { g: &mut game, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }, &moves, ZoneReason::Destroy);
    assert_eq!(new.iter().map(|&id| game.state.obj(id).owner).collect::<Vec<_>>(), [FIRST, ACTIVE, THIRD]);
}

#[test]
fn players_milling_together_order_their_effects_in_turn_order() {
    let game = game(&[&ONE, &OTHER]);
    let asked = questions(&game, |cx| { mill_together(cx, &[(FIRST, 1), (THIRD, 0), (ACTIVE, 1)]); });
    let counts = asked.iter().take_while(|r| matches!(r.kind, RequestKind::ChooseReplacement { subject: None, .. })).count();
    let (counts, cards) = asked.split_at(counts);
    assert_eq!(players(counts), IN_TURN);
    assert!(players(cards).is_sorted_by_key(|p| IN_TURN.iter().position(|q| q == p)), "{cards:?}");
}

/// A player makes every choice of how theirs enters before the next: the active player's is of the second step, the other
/// players' of the first.
#[test]
fn how_permanents_enter_together_is_chosen_in_turn_order() {
    let mut game = game(&[]);
    let objects = [(&FIRST_STEP, FIRST), (&SECOND_STEP, ACTIVE), (&FIRST_STEP, THIRD)]
        .map(|(def, p)| (put(&mut game, def, p, Zone::hand(p)), p, false));
    let asked = questions(&game, |cx| { let _ = put_onto_battlefield(cx, &objects, ZoneReason::Other); });
    assert_eq!(players(&asked), IN_TURN);
    let host = put(&mut game, &CREATURE, FIRST, Zone::BATTLEFIELD);
    let attached = objects.map(|(id, p, _)| (id, p, host));
    let asked = questions(&game, |cx| { let _ = put_all_onto_battlefield_attached(cx, &attached); });
    assert_eq!(players(&asked), IN_TURN);
}

#[test]
fn how_tokens_enter_together_is_chosen_in_turn_order_and_they_arrive_as_asked_for() {
    let game = game(&[]);
    let tokens = [(&FIRST_STEP, FIRST), (&SECOND_STEP, THIRD), (&SECOND_STEP, ACTIVE)].map(|(def, p)| (game.cards.id_of(def), p));
    let made = std::cell::RefCell::new(Vec::new());
    let asked = questions(&game, |cx| {
        if let Ok(ids) = cantrip_api::Game::create_tokens_together(cx, &tokens) {
            *made.borrow_mut() = ids.iter().map(|&id| cx.s().obj(id).controller).collect();
        }
    });
    assert_eq!(players(&asked), IN_TURN);
    assert_eq!(*made.borrow(), [FIRST, THIRD, ACTIVE]);
}

/// A commander another player controls goes to its owner's command zone if its owner says so (CR 903.9b), in the owner's turn.
#[test]
fn a_commanders_owner_is_asked_in_their_own_turn() {
    let mut game = game(&[]);
    game.state.commander = true;
    let theirs = creatures(&mut game);
    for (&id, controller) in theirs.iter().zip([FIRST, FIRST, ACTIVE]) {
        game.state.update_obj(id, |o| {
            o.commander = true;
            o.commander_id = Some(id);
            o.controller = controller;
        });
    }
    let moves: Vec<Moving> = theirs.iter().map(|&id| Moving::to(id, Zone::hand(game.state.obj(id).owner))).collect();
    let asked = questions(&game, |cx| { move_together(cx, &moves, ZoneReason::Other); });
    assert_eq!(players(&asked), IN_TURN);
}
