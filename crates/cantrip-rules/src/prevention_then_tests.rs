//! Prevention effects a spell or ability made that do more than prevent (CR 615.5), and "the next time ... would deal
//! damage, prevent that damage" (CR 615.8), over test cards: the rest of the effect happens once the damage event has been
//! dealt and is told what was prevented; the "next time" is used up by the one event; neither applies to damage that can't
//! be prevented unless its rest doesn't depend on the prevention (CR 615.12, `PreventionThen`); both are ordered with the other effects on the damage (CR 616.1); and the source chosen is
//! asked of as it last existed (CR 608.2h, 609.7a).

use crate::ops::{damage, damage_together, exile_all, move_to};
use crate::{Cx, Game, Setup};
use cantrip_api::*;
use cantrip_mechanics::prevention;

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

static BEAR: CardDef = CardDef {
    name: "Prevention Then Test Bear",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(3),
    ..CardDef::BLANK
};

/// "[The effect's source] deals that much damage to that source's controller" (Deflecting Palm): the chosen source's controller
/// as it last existed (CR 608.2h).
fn deflect(g: &mut dyn cantrip_api::Game, asker: &Asker, chosen: ObjectId, prevented: &[Prevented]) -> Vec<Together> {
    vec![Together::Damage { source: asker.source, to: Target::Player(g.controller(chosen)), amount: Prevented::total(prevented) }]
}

/// "[The effect's source] deals that much damage to [the other player]" (Refraction Trap's "any target", as a fixed one).
fn to_them(_: &mut dyn cantrip_api::Game, asker: &Asker, _: ObjectId, prevented: &[Prevented]) -> Vec<Together> {
    vec![Together::Damage { source: asker.source, to: Target::Player(THEM), amount: Prevented::total(prevented) }]
}

/// The parts it was told of, as life its controller gains: one for each part, so a test can count them.
fn count_parts(_: &mut dyn cantrip_api::Game, asker: &Asker, _: ObjectId, prevented: &[Prevented]) -> Vec<Together> {
    vec![Together::Life { player: asker.controller, amount: prevented.len() as i32 }]
}

/// "Put that many +1/+1 counters on it" (Gatta and Luzzu): on the creature the effect is about.
fn counters(_: &mut dyn cantrip_api::Game, _: &Asker, about: ObjectId, damage: &[Prevented]) -> Vec<Together> {
    vec![Together::PutCounters { on: about, kind: CounterKind::PlusOne, count: Prevented::total(damage) }]
}

static PALM: CardDef = CardDef {
    name: "Prevention Then Test Palm",
    types: TypeSet::of(&[CardType::Instant]),
    granted_preventions: &[
        GrantedPreventionDef {
            then: Some(PreventionThen::IfPrevented(deflect)),
            text: "The next time a source of your choice would deal damage to you this turn, prevent that damage. If damage is prevented this way, Prevention Then Test Palm deals that much damage to that source's controller.",
            ..prevention::FROM_CHOSEN_SOURCE
        },
        GrantedPreventionDef { then: Some(PreventionThen::IfPrevented(to_them)), ..prevention::ANY_DAMAGE },
        prevention::ANY_DAMAGE,
        GrantedPreventionDef { then: Some(PreventionThen::IfPrevented(count_parts)), ..prevention::FROM_CHOSEN_SOURCE },
        prevention::FROM_CHOSEN_SOURCE,
        GrantedPreventionDef { then: Some(PreventionThen::Regardless(counters)), ..prevention::ANY_DAMAGE },
    ],
    granted_replacements: &[
        granted_replacement(ReplacementKind::Damage, never_applies, leave_it, "a replacement about its object"),
        granted_replacement(ReplacementKind::Damage, never_applies, leave_it, "deals that much damage instead")
            .text("Prevention Then Test Palm deals that much damage instead."),
    ],
    delayed: &[
        delayed_trigger(nothing, "Return that card to the battlefield at the beginning of the next end step."),
        delayed_trigger(nothing, "At the beginning of the next end step, Prevention Then Test Palm deals 2 damage to each opponent."),
    ],
    ..CardDef::BLANK
};

fn nothing(_: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> {
    Ok(())
}

fn never_applies(_: &dyn Query, _: &Asker, _: ObjectId, _: &Proposal) -> bool {
    false
}

fn leave_it(_: &dyn Query, _: &Asker, _: ObjectId, _: &mut Proposal) {}

/// Its replacement definitions, by index in `granted_replacements`: one about an object, one whose text names the Palm.
const REPLACE_ABOUT: u8 = 0;
const REPLACE_NAMING: u8 = 1;

/// Its delayed abilities, by index in `delayed`: one about what it returns, one naming the Palm itself.
const ABOUT_A_CARD: u8 = 0;
const NAMING_ITSELF: u8 = 1;

/// Its definitions, by index in `granted_preventions`.
const DEFLECT: u8 = 0;
const REFRACT: u8 = 1;
const PLAIN: u8 = 2;
const COUNT: u8 = 3;
const PLAIN_FROM_CHOSEN: u8 = 4;
const COUNTERS: u8 = 5;

fn prevented_to_you(_: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::DamagePrevented { target: Target::Player(p), amount, effect, .. } if p == asker.controller => {
            Some(Fired { subject: Target::Player(p), data: [amount, effect] })
        }
        _ => None,
    }
}

/// "Whenever damage that would be dealt to you is prevented, ..." (CR 615.13).
static WATCHER: CardDef = CardDef {
    name: "Prevention Then Test Watcher",
    types: TypeSet::of(&[CardType::Enchantment]),
    abilities: &[triggered(when_asked(EventMask::DAMAGE_PREVENTED, prevented_to_you), nothing, "Whenever damage that would be dealt to you is prevented, do nothing.")
        .sums_per_subject()
        .batch_by_data()],
    ..CardDef::BLANK
};

struct Table {
    game: Game,
    /// The resolved spell whose effects these are, in its owner's graveyard.
    palm: ObjectId,
    /// A creature THEM controls, the source chosen.
    bear: ObjectId,
    /// Another creature THEM controls, a source no effect watches.
    other: ObjectId,
    /// A creature YOU control.
    mine: ObjectId,
}

fn table() -> Table {
    let cards: &'static CardTable = Box::leak(Box::new(CardTable::new([&BEAR, &PALM, &WATCHER, &ALL, &THAT, &ONE, &HALF])));
    let mut game = Game::new(cards, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
    // Turn 1: no turn of the game is one in which damage can't be prevented (`no_prevention_turn` starts at 0).
    game.state.update_turn(|t| t.number = 1);
    let put = |game: &mut Game, card: &'static CardDef, owner: PlayerId, zone: Zone| {
        let id = game.state.push_obj(Obj::new(cards.id_of(card), owner, zone));
        game.state.zone_push(zone, id);
        id
    };
    let palm = put(&mut game, &PALM, YOU, Zone::graveyard(YOU));
    let bear = put(&mut game, &BEAR, THEM, Zone::BATTLEFIELD);
    let other = put(&mut game, &BEAR, THEM, Zone::BATTLEFIELD);
    let mine = put(&mut game, &BEAR, YOU, Zone::BATTLEFIELD);
    Table { game, palm, bear, other, mine }
}

fn cx(game: &mut Game) -> Cx<'_> {
    Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

/// A frame to ask questions in, its answers given in advance: what the run reads back as it asks (`Cx::ask_core`).
fn answered(cx: &mut Cx, answers: &[Answer]) {
    let frame = cx.s().agenda.len();
    cx.st().frame_push(cantrip_state::Frame::new(cantrip_state::FrameKind::BeginStep));
    for answer in answers {
        cx.st().update_frame(frame, |f| f.answers.push((None, answer.clone())));
    }
    cx.frame = frame;
}

/// The effect of the Palm's `index`th definition about `affected`, of damage to `to`, until end of turn.
fn shield(cx: &mut Cx, palm: ObjectId, affected: ObjectId, index: u8, to: Target, shield: Shield) {
    let card = cx.s().obj(palm).card;
    cantrip_api::Game::add_effect(cx, palm, affected, EffectKind::Prevention { card, index, to, shield }, Duration::EndOfTurn);
}

fn prevention_effects(cx: &Cx) -> Vec<Shield> {
    cx.s().effects.iter().filter_map(|e| match e.kind {
        EffectKind::Prevention { shield, .. } => Some(shield),
        _ => None,
    }).collect()
}

/// The damage events in the history, in order: source, recipient, amount.
fn dealt(cx: &Cx) -> Vec<(ObjectId, Target, u32)> {
    cx.g.log.iter().filter_map(|r| match r.event {
        Event::Damage { source, target, amount, .. } => Some((source, target, amount)),
        _ => None,
    }).collect()
}

fn prevented(cx: &Cx) -> Vec<(ObjectId, Target, u32)> {
    cx.g.log.iter().filter_map(|r| match r.event {
        Event::DamagePrevented { source, target, amount, .. } => Some((source, target, amount)),
        _ => None,
    }).collect()
}

/// CR 609.7a: "the next time a source of your choice would deal damage to any target" refers to the chosen source after it
/// has left: its damage to the creature named is prevented once, and its damage to another is not. An effect about the
/// creature itself ends with that creature (CR 400.7).
#[test]
fn a_shield_over_a_creature_outlives_the_source_chosen() {
    let Table { mut game, palm, bear, other, mine } = table();
    let mut cx = cx(&mut game);
    shield(&mut cx, palm, bear, PLAIN_FROM_CHOSEN, Target::Object(mine), Shield::NextTime);
    exile_all(&mut cx, &[bear]);
    crate::ops::settle_lasting_and_control(&mut cx);
    assert_eq!(prevention_effects(&cx), [Shield::NextTime], "it is not ended with the source");
    assert_eq!(damage(&mut cx, bear, Target::Object(other), 1, false), 1, "damage to another creature is dealt");
    assert_eq!(damage(&mut cx, bear, Target::Object(mine), 2, false), 0, "a leaves-the-battlefield ability's, say");
    assert_eq!(prevented(&cx), [(bear, Target::Object(mine), 2)]);
    assert_eq!(damage(&mut cx, bear, Target::Object(mine), 1, false), 1, "the next time only");
}

/// Puts a Watcher of YOURs on the battlefield.
fn watch(game: &mut Game) {
    let id = game.state.push_obj(Obj::new(game.cards.id_of(&WATCHER), YOU, Zone::BATTLEFIELD));
    game.state.zone_push(Zone::BATTLEFIELD, id);
}

/// What each triggering of the Watcher's was told was prevented, in the order they triggered.
fn told(cx: &Cx) -> Vec<u32> {
    cx.s().triggers.iter().map(|t| t.data[0]).collect()
}

/// CR 615.13: an ability that triggers on damage to you being prevented triggers once for each prevention effect applied to
/// damage dealt at once, with all that effect prevented - whatever it would have been dealt by - and once more for the next event.
/// Two effects of one source are two; damage to another player or a creature triggers nothing.
#[test]
fn prevention_triggers_once_for_each_effect_applied_to_the_event() {
    let Table { mut game, palm, bear, other, mine } = table();
    watch(&mut game);
    let mut cx = cx(&mut game);
    let both = [(bear, Target::Player(YOU), 3), (other, Target::Player(YOU), 2), (bear, Target::Object(mine), 1), (bear, Target::Player(THEM), 1)];
    shield(&mut cx, palm, palm, PLAIN, Target::Player(YOU), Shield::All);
    shield(&mut cx, palm, mine, PLAIN, Target::Object(mine), Shield::All);
    damage_together(&mut cx, &both);
    assert_eq!(told(&cx), [5], "one effect, two sources");
    damage_together(&mut cx, &[(other, Target::Player(YOU), 2)]);
    assert_eq!(told(&cx), [5, 2], "another event");
}

fn to_you(_: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    d.target == Target::Player(asker.controller)
}

fn one(_: &dyn Query, _: &Asker, _: &DamageEvent) -> u32 {
    1
}

fn half(_: &dyn Query, _: &Asker, d: &DamageEvent) -> u32 {
    d.amount.div_ceil(2)
}

const fn armor(name: &'static str, preventions: &'static [PreventionDef]) -> CardDef {
    CardDef { name, types: TypeSet::of(&[CardType::Artifact]), preventions, ..CardDef::BLANK }
}

/// "Prevent all damage that would be dealt to you."
static ALL: CardDef = armor("Prevention Then Test All", &[PreventionDef { hint: "all", applies: to_you, amount: PreventionAmount::All, then: None }]);
/// "If a source would deal damage to you, prevent that damage", "... prevent 1 of that damage", "... prevent half that damage".
static THAT: CardDef = armor("Prevention Then Test That", &[PreventionDef { hint: "that", applies: to_you, amount: PreventionAmount::AllOfEachSource, then: None }]);
static ONE: CardDef = armor("Prevention Then Test One", &[PreventionDef { hint: "one", applies: to_you, amount: PreventionAmount::Specific(one), then: None }]);
static HALF: CardDef = armor("Prevention Then Test Half", &[PreventionDef { hint: "half", applies: to_you, amount: PreventionAmount::Relative(half), then: None }]);

/// CR 615.10, 615.13: a static ability's effect about what "a source" would deal is applied separately to each source's damage dealt
/// at one time, and triggers for each; one that prevents all damage is applied once to all of it.
#[test]
fn an_effect_about_a_source_is_applied_to_each_sources_damage() {
    for (card, triggered, life) in [(&ALL, vec![5], 20), (&THAT, vec![3, 2], 20), (&ONE, vec![1, 1], 17), (&HALF, vec![2, 1], 18)] {
        let Table { mut game, bear, other, .. } = table();
        watch(&mut game);
        let id = game.state.push_obj(Obj::new(game.cards.id_of(card), YOU, Zone::BATTLEFIELD));
        game.state.zone_push(Zone::BATTLEFIELD, id);
        let mut cx = cx(&mut game);
        damage_together(&mut cx, &[(bear, Target::Player(YOU), 3), (other, Target::Player(YOU), 2)]);
        assert_eq!(told(&cx), triggered, "{}", card.name);
        assert_eq!(cx.s().player(YOU).life, life, "{}", card.name);
    }
}

/// CR 615.7, 615.13: two shields of one source that each prevent some of one source's damage are two effects.
#[test]
fn two_shields_of_one_source_are_two_prevention_effects() {
    let Table { mut game, palm, bear, .. } = table();
    watch(&mut game);
    let mut cx = cx(&mut game);
    shield(&mut cx, palm, palm, PLAIN, Target::Player(YOU), Shield::Next(1));
    shield(&mut cx, palm, palm, PLAIN, Target::Player(YOU), Shield::Next(2));
    answered(&mut cx, &[Answer::Index(0)]);
    assert_eq!(damage(&mut cx, bear, Target::Player(YOU), 4, false), 1);
    assert_eq!(told(&cx), [1, 2]);
    assert_eq!(cx.s().player(YOU).life, 19);
}

/// CR 616.1, 615.13: with several effects that would each prevent all of it, the player dealt damage by two sources at once
/// chooses which prevents each source's - one effect for both, or each its own - where an ability triggers on it; without one
/// it shows nowhere and nothing is asked.
#[test]
fn which_of_two_effects_prevents_each_sources_damage_is_chosen_where_it_shows() {
    for (picks, triggered) in [([0, 0], vec![5]), ([0, 1], vec![3, 2]), ([1, 1], vec![5])] {
        let Table { mut game, palm, bear, other, .. } = table();
        watch(&mut game);
        let mut cx = cx(&mut game);
        shield(&mut cx, palm, palm, PLAIN, Target::Player(YOU), Shield::All);
        shield(&mut cx, palm, palm, PLAIN, Target::Player(YOU), Shield::All);
        answered(&mut cx, &picks.map(Answer::Index));
        assert_eq!(damage_together(&mut cx, &[(bear, Target::Player(YOU), 3), (other, Target::Player(YOU), 2)]), [0, 0]);
        assert_eq!(cx.cursor, 2, "both are asked");
        assert_eq!(told(&cx), triggered, "{picks:?}");
    }
    for watched in [false, true] {
        let Table { mut game, palm, bear, other, .. } = table();
        if watched {
            watch(&mut game);
        }
        let mut cx = cx(&mut game);
        shield(&mut cx, palm, palm, PLAIN, Target::Player(YOU), Shield::All);
        shield(&mut cx, palm, palm, PLAIN, Target::Player(YOU), Shield::All);
        answered(&mut cx, &[]);
        let hits = [(bear, Target::Player(YOU), 3), (other, Target::Player(YOU), 2)];
        damage_together(&mut cx, if watched { &hits[..1] } else { &hits });
        assert_eq!(cx.cursor, 0, "nothing to tell them apart");
    }
}

/// CR 702.16e, 702.16h, 702.16m, 615.13: a player's protections from two colors are two prevention effects, though one source
/// gave both, and from one color, given twice, one. A source of both colors is prevented by whichever the player chooses.
#[test]
fn each_quality_of_protection_is_a_prevention_effect() {
    let color = |cx: &mut Cx, id, colors: &[Color]| {
        let set = colors.iter().fold(ColorSet::NONE, |set, &c| set.with(c));
        cantrip_api::Game::add_effect(cx, id, id, EffectKind::SetColors(set), Duration::Indefinite);
    };
    let protect = |cx: &mut Cx, palm, color| {
        cantrip_api::Game::add_player_effect(cx, YOU, palm, EffectKind::PlayerProtection(ColorSet::of(color)), Duration::EndOfTurn);
    };
    for (first, second, picks, triggered) in [
        (Color::Red, Color::Red, vec![], vec![5]),
        (Color::Red, Color::White, vec![0], vec![5]),
        (Color::Red, Color::White, vec![1], vec![3, 2]),
    ] {
        let Table { mut game, palm, bear, other, .. } = table();
        watch(&mut game);
        let mut cx = cx(&mut game);
        color(&mut cx, bear, &[Color::Red]);
        color(&mut cx, other, &[Color::White, Color::Red]);
        protect(&mut cx, palm, first);
        protect(&mut cx, palm, second);
        answered(&mut cx, &picks.iter().map(|&i| Answer::Index(i)).collect::<Vec<_>>());
        assert_eq!(damage_together(&mut cx, &[(bear, Target::Player(YOU), 3), (other, Target::Player(YOU), 2)]), [0, 0]);
        assert_eq!(cx.cursor, picks.len(), "{first:?} and {second:?}");
        let mut amounts = told(&cx);
        amounts.sort_unstable_by_key(|n| std::cmp::Reverse(*n));
        assert_eq!(amounts, triggered, "{first:?} and {second:?}, {picks:?}");
    }
}

/// CR 615.8, 615.5: the next time the chosen source would deal damage to you, all of it is prevented and the effect is used
/// up; then the Palm deals that much damage to the source's controller. The next damage from it is dealt normally, and
/// damage from a source the effect does not watch was never its to prevent.
#[test]
fn the_next_time_is_used_up_by_one_event_and_its_rest_deals_that_much() {
    let Table { mut game, palm, bear, other, .. } = table();
    let mut cx = cx(&mut game);
    shield(&mut cx, palm, bear, DEFLECT, Target::Player(YOU), Shield::NextTime);
    assert_eq!(damage(&mut cx, other, Target::Player(YOU), 1, false), 1, "another source's damage is dealt");
    assert_eq!(prevention_effects(&cx), [Shield::NextTime], "and does not use the effect up");
    assert_eq!(damage(&mut cx, bear, Target::Player(YOU), 3, true), 0);
    assert_eq!(cx.s().player(YOU).life, 19);
    assert_eq!(cx.s().player(THEM).life, 17, "the Palm deals the 3 prevented to the source's controller");
    assert_eq!(prevented(&cx), [(bear, Target::Player(YOU), 3)]);
    assert_eq!(dealt(&cx), [(other, Target::Player(YOU), 1), (palm, Target::Player(THEM), 3)], "dealt by the Palm, after the prevention");
    assert!(prevention_effects(&cx).is_empty(), "used up");
    assert_eq!(damage(&mut cx, bear, Target::Player(YOU), 2, false), 2, "the next damage from it is dealt normally");
    assert_eq!(cx.s().player(YOU).life, 17);
    assert_eq!(cx.s().player(THEM).life, 17);
}

/// CR 615.5: the rest of a shield's effect is told how much it prevented, not how much would have been dealt, and happens
/// after the damage event - the 1 the shield left is dealt first.
#[test]
fn the_rest_of_a_shield_gets_the_amount_prevented_after_the_event() {
    let Table { mut game, palm, bear, .. } = table();
    let mut cx = cx(&mut game);
    shield(&mut cx, palm, palm, REFRACT, Target::Player(YOU), Shield::Next(2));
    assert_eq!(damage(&mut cx, bear, Target::Player(YOU), 3, false), 1);
    assert_eq!(cx.s().player(YOU).life, 19);
    assert_eq!(cx.s().player(THEM).life, 18, "2 prevented, 2 dealt to them");
    assert_eq!(dealt(&cx), [(bear, Target::Player(YOU), 1), (palm, Target::Player(THEM), 2)]);
    assert!(prevention_effects(&cx).is_empty(), "the shield is used up");
}

/// CR 510.2, 615.5: combat damage is one event too - the rest of a shield's effect runs once it has been dealt, in the
/// combat damage step, before anything else happens.
#[test]
fn the_rest_of_a_shield_runs_after_combat_damage() {
    let Table { mut game, palm, bear, .. } = table();
    game.state.update_turn(|t| t.active = THEM);
    game.state.set_attackers(vec![Attacker::new(bear, Target::Player(YOU), YOU, TypeSet::NONE)]);
    game.state.update_turn(|t| t.set_step(Step::CombatDamage));
    let frame = game.state.agenda.len();
    game.state.frame_push(cantrip_state::Frame::new(cantrip_state::FrameKind::BeginStep));
    let mut cx = cx(&mut game);
    cx.frame = frame;
    shield(&mut cx, palm, palm, REFRACT, Target::Player(YOU), Shield::Next(2));
    crate::turn::begin_step(&mut cx).expect("no questions");
    assert_eq!(cx.s().player(YOU).life, 19, "the 1 the shield left");
    assert_eq!(cx.s().player(THEM).life, 18, "the 2 prevented, dealt to them");
    assert_eq!(dealt(&cx), [(bear, Target::Player(YOU), 1), (palm, Target::Player(THEM), 2)]);
}

/// CR 615.8, 120.2: "the next time [the source] would deal damage" (of damage to anyone) is one damage event however many
/// recipients it has: every part of it is prevented, the rest of the effect runs once and is told of each part, and the
/// effect is used up after it - not after the first part.
#[test]
fn the_next_time_prevents_every_part_of_one_simultaneous_event() {
    let Table { mut game, palm, bear, mine, .. } = table();
    let mut cx = cx(&mut game);
    shield(&mut cx, palm, bear, COUNT, Target::None, Shield::NextTime);
    let hits = [(bear, Target::Player(YOU), 2), (bear, Target::Object(mine), 2)];
    assert_eq!(damage_together(&mut cx, &hits), [0, 0]);
    assert_eq!(cx.s().obj(mine).damage, 0);
    assert_eq!(cx.s().player(YOU).life, 22, "told of both parts, once");
    assert!(prevention_effects(&cx).is_empty());
    assert_eq!(damage_together(&mut cx, &hits), [2, 2], "the next event is dealt");
}

/// CR 615.12: damage that can't be prevented isn't, the rest of the effect ("if damage is prevented this way") does
/// nothing, and the effect is not used up by it (CR 609.7b).
#[test]
fn damage_that_cant_be_prevented_leaves_the_effect_and_does_nothing_more() {
    let Table { mut game, palm, bear, .. } = table();
    let mut cx = cx(&mut game);
    shield(&mut cx, palm, bear, DEFLECT, Target::Player(YOU), Shield::NextTime);
    cantrip_api::Game::damage_cant_be_prevented(&mut cx);
    assert_eq!(damage(&mut cx, bear, Target::Player(YOU), 3, false), 3);
    assert_eq!(cx.s().player(YOU).life, 17);
    assert_eq!(cx.s().player(THEM).life, 20);
    assert!(prevented(&cx).is_empty());
    assert_eq!(prevention_effects(&cx), [Shield::NextTime]);
}

/// CR 615.12, 615.12a: "prevent that damage and put that many +1/+1 counters on it" applies to damage that can't be prevented,
/// once: it is dealt, none of it recorded as prevented, and the counters are put on the creature all the same. Another
/// "if damage is prevented this way" on the same damage does nothing, and its shield is whole.
#[test]
fn a_rest_that_does_not_depend_on_the_prevention_follows_damage_that_cant_be_prevented() {
    let Table { mut game, palm, bear, mine, .. } = table();
    let mut cx = cx(&mut game);
    let to = Target::Object(mine);
    shield(&mut cx, palm, mine, COUNTERS, to, Shield::All);
    shield(&mut cx, palm, palm, REFRACT, to, Shield::Next(2));
    cantrip_api::Game::damage_cant_be_prevented(&mut cx);
    assert_eq!(damage(&mut cx, bear, to, 2, false), 2);
    assert_eq!((cx.s().obj(mine).damage, cx.s().obj(mine).counters(CounterKind::PlusOne)), (2, 2));
    assert_eq!(damage(&mut cx, bear, to, 1, true), 1, "each event once more");
    assert_eq!((cx.s().obj(mine).damage, cx.s().obj(mine).counters(CounterKind::PlusOne)), (3, 3));
    assert!(prevented(&cx).is_empty());
    assert_eq!(cx.s().player(THEM).life, 20);
    assert_eq!(prevention_effects(&cx), [Shield::All, Shield::Next(2)]);
}

/// CR 615.13, 615.5: the same effect on damage it prevents, dealt by two sources at the same time, counts all of it at once; and two
/// such effects on damage that can't be prevented each do their own (CR 615.12).
#[test]
fn a_rest_that_does_not_depend_on_the_prevention_counts_every_part_of_the_event() {
    for (unpreventable, effects, damage, counters) in [(false, 1, 0, 5), (true, 1, 5, 5), (true, 2, 5, 10)] {
        let Table { mut game, palm, bear, other, mine } = table();
        let mut cx = cx(&mut game);
        let to = Target::Object(mine);
        for _ in 0..effects {
            shield(&mut cx, palm, mine, COUNTERS, to, Shield::All);
        }
        if unpreventable {
            cantrip_api::Game::damage_cant_be_prevented(&mut cx);
        }
        answered(&mut cx, &[Answer::Index(0), Answer::Index(0)]);
        damage_together(&mut cx, &[(bear, to, 2), (other, to, 3)]);
        assert_eq!((cx.s().obj(mine).damage, cx.s().obj(mine).counters(CounterKind::PlusOne)), (damage, counters));
        assert_eq!(prevented(&cx).len(), if unpreventable { 0 } else { 2 });
    }
}

/// CR 616.1: ordered with a shield by the creature's controller: the shield first prevents 2 and the counters count the 1
/// left; the counters' effect first prevents all 3, and the shield is untouched.
#[test]
fn a_rest_that_does_not_depend_on_the_prevention_counts_what_an_earlier_effect_left() {
    // Offered in the order of their definitions: the plain shield, then the counters.
    for (first, counters, left) in [(0, 1, vec![Shield::All]), (1, 3, vec![Shield::All, Shield::Next(2)])] {
        let Table { mut game, palm, bear, mine, .. } = table();
        let mut cx = cx(&mut game);
        let to = Target::Object(mine);
        shield(&mut cx, palm, mine, COUNTERS, to, Shield::All);
        shield(&mut cx, palm, palm, PLAIN, to, Shield::Next(2));
        answered(&mut cx, &[Answer::Index(first)]);
        assert_eq!(damage(&mut cx, bear, to, 3, false), 0);
        assert_eq!(cx.cursor, 1, "the order was asked");
        assert_eq!(cx.s().obj(mine).counters(CounterKind::PlusOne), counters);
        assert_eq!(prevention_effects(&cx), left);
    }
}

/// "During that turn, damage can't be prevented" of an extra turn (CR 615.12, 611.2a; Alchemist's Gambit): the damage of any other
/// turn is prevented, and that turn's is dealt to a player and to a permanent alike.
#[test]
fn damage_cant_be_prevented_in_the_extra_turn_the_effect_is_about_alone() {
    for (extra, dealt) in [(0, 0), (6, 0), (7, 3)] {
        let Table { mut game, palm, bear, mine, .. } = table();
        let mut cx = cx(&mut game);
        shield(&mut cx, palm, palm, PLAIN, Target::Player(YOU), Shield::Next(3));
        shield(&mut cx, palm, palm, PLAIN, Target::Object(mine), Shield::Next(3));
        cantrip_api::Game::add_player_effect(&mut cx, THEM, palm, EffectKind::DamageCantBePrevented, Duration::EndOfExtraTurn(7));
        cx.st().update_turn(|t| t.extra = extra);
        assert_eq!(damage(&mut cx, bear, Target::Player(YOU), 3, false), dealt, "extra turn {extra}");
        assert_eq!(damage(&mut cx, bear, Target::Object(mine), 3, false), dealt, "extra turn {extra}");
    }
}

/// CR 616.1: a "next time" with more to do is ordered with a shield on the same damage by the player dealt it, and the
/// order changes what happens. The shield first prevents 2 and the Palm the 1 left, which it deals; the Palm first prevents
/// all 3, which it deals, and the shield is untouched.
#[test]
fn the_player_dealt_the_damage_orders_it_with_a_shield() {
    for (first, them, left) in [(1, 19, Vec::new()), (0, 17, vec![Shield::Next(2)])] {
        let Table { mut game, palm, bear, .. } = table();
        let mut cx = cx(&mut game);
        shield(&mut cx, palm, bear, DEFLECT, Target::Player(YOU), Shield::NextTime);
        shield(&mut cx, palm, palm, PLAIN, Target::Player(YOU), Shield::Next(2));
        answered(&mut cx, &[Answer::Index(first)]);
        assert_eq!(damage(&mut cx, bear, Target::Player(YOU), 3, false), 0);
        assert_eq!(cx.cursor, 1, "the order was asked");
        assert_eq!(cx.s().player(YOU).life, 20);
        assert_eq!(cx.s().player(THEM).life, them);
        assert_eq!(prevention_effects(&cx), left);
    }
}

/// CR 616.1f, 609.7b: another effect applied first prevents all the damage; what is left is no damage the "next time"
/// applies to (0 damage is no event), so it prevents nothing, does nothing more, and is not used up.
#[test]
fn damage_another_effect_prevented_in_full_leaves_the_next_time_waiting() {
    let Table { mut game, palm, bear, .. } = table();
    let mut cx = cx(&mut game);
    shield(&mut cx, palm, bear, DEFLECT, Target::Player(YOU), Shield::NextTime);
    shield(&mut cx, palm, palm, PLAIN, Target::Player(YOU), Shield::All);
    answered(&mut cx, &[Answer::Index(1)]);
    assert_eq!(damage(&mut cx, bear, Target::Player(YOU), 3, false), 0);
    assert_eq!(cx.cursor, 1, "the order was asked: which applies first matters");
    assert_eq!(cx.s().player(THEM).life, 20);
    assert_eq!(prevented(&cx).len(), 1);
    assert_eq!(prevention_effects(&cx), [Shield::NextTime, Shield::All]);
}

/// CR 608.2h: a source that has left the battlefield deals its damage as it last existed (a dies trigger's), and "that
/// source's controller" is its controller then - not its owner, whose exile it is in now.
#[test]
fn a_source_that_has_left_is_asked_of_as_it_last_existed() {
    let Table { mut game, palm, bear, .. } = table();
    game.state.update_obj(bear, |o| o.owner = YOU);
    let mut cx = cx(&mut game);
    shield(&mut cx, palm, bear, DEFLECT, Target::Player(YOU), Shield::NextTime);
    assert_eq!(exile_all(&mut cx, &[bear]).len(), 1);
    assert_eq!(damage(&mut cx, bear, Target::Player(YOU), 3, false), 0);
    assert_eq!(cx.s().player(YOU).life, 20);
    assert_eq!(cx.s().player(THEM).life, 17, "its last controller is dealt the damage");
}

/// CR 609.7a: a permanent spell chosen as the source is the permanent it becomes as it resolves, too; once that permanent
/// has left, the new object is not it (CR 400.7).
#[test]
fn a_chosen_permanent_spell_is_the_permanent_it_becomes() {
    let Table { mut game, palm, .. } = table();
    let card = game.cards.id_of(&BEAR);
    let spell = game.state.push_obj(Obj::new(card, THEM, Zone::STACK));
    game.state.zone_push(Zone::STACK, spell);
    let mut cx = cx(&mut game);
    shield(&mut cx, palm, spell, DEFLECT, Target::Player(YOU), Shield::NextTime);
    let permanent = move_to(&mut cx, spell, Zone::BATTLEFIELD);
    assert_ne!(permanent, spell);
    assert_eq!(damage(&mut cx, permanent, Target::Player(YOU), 3, true), 0);
    assert_eq!(cx.s().player(THEM).life, 17);
    // "Any damage dealt by the permanent that spell becomes": once it has left too, as it last existed (Perilous Myr dying).
    shield(&mut cx, palm, spell, DEFLECT, Target::Player(YOU), Shield::NextTime);
    let card = exile_all(&mut cx, &[permanent])[0];
    assert_eq!(damage(&mut cx, permanent, Target::Player(YOU), 3, false), 0, "the permanent, after it has left");
    assert_eq!(cx.s().player(THEM).life, 14);
    shield(&mut cx, palm, spell, DEFLECT, Target::Player(YOU), Shield::NextTime);
    let again = move_to(&mut cx, card, Zone::BATTLEFIELD);
    assert_eq!(damage(&mut cx, again, Target::Player(YOU), 2, false), 2, "a new object after that");
}

/// CR 609.7a: the sources a player may choose - permanents, spells, objects an object on the stack refers to even after they
/// have left, objects a waiting prevention effect refers to - and "the next time a source of your choice would deal damage
/// to you" asks for one as it resolves and watches it. A resolved spell whose waiting effect never names it (Fog's "prevent
/// all combat damage") is no object that effect refers to; one whose effect does ("Deflecting Palm deals that much damage")
/// is.
#[test]
fn a_source_of_your_choice_is_chosen_as_the_effect_resolves() {
    let Table { mut game, palm, bear, other, mine } = table();
    let cards = game.cards;
    let spell = game.state.push_obj(Obj::new(cards.id_of(&PALM), YOU, Zone::STACK));
    game.state.zone_push(Zone::STACK, spell);
    let named = game.state.push_obj(Obj::new(cards.id_of(&PALM), YOU, Zone::graveyard(YOU)));
    game.state.zone_push(Zone::graveyard(YOU), named);
    let mut cx = cx(&mut game);
    let item = crate::actions::stack_item(StackKind::Spell, spell, AbilityRef::spell(cards.id_of(&PALM)), YOU, &[]);
    cx.st().stack_push(item);
    shield(&mut cx, palm, mine, PLAIN, Target::Object(mine), Shield::All);
    shield(&mut cx, palm, palm, PLAIN, Target::None, Shield::All);
    assert_eq!(prevention::damage_sources(&cx), [bear, other, mine, spell], "effects that never name the Palm");
    shield(&mut cx, named, bear, DEFLECT, Target::Player(YOU), Shield::NextTime);
    assert_eq!(prevention::damage_sources(&cx), [bear, other, mine, spell, named], "one that names its source");
    cx.st().effects_retain(|e| e.source != palm);
    answered(&mut cx, &[Answer::Cards(vec![other])]);
    let item = cx.s().stack[0];
    assert!(matches!(prevention::next_time_chosen_source_would_damage_you(&mut cx, &item, DEFLECT), Ok(Some(o)) if o == other));
    assert_eq!(damage(&mut cx, other, Target::Player(YOU), 2, false), 0);
    assert_eq!(cx.s().player(THEM).life, 18, "dealt by the spell");
}

/// CR 615.8, 609.7b: a "next time" that does nothing more is used up by the one event all the same, and damage it prevents
/// none of (another source's) leaves it waiting.
#[test]
fn a_next_time_with_nothing_more_to_do_is_used_up_by_one_event() {
    let Table { mut game, palm, bear, other, .. } = table();
    let mut cx = cx(&mut game);
    shield(&mut cx, palm, bear, PLAIN_FROM_CHOSEN, Target::Player(YOU), Shield::NextTime);
    assert_eq!(damage(&mut cx, other, Target::Player(YOU), 1, false), 1);
    assert_eq!(prevention_effects(&cx), [Shield::NextTime], "another source's damage leaves it waiting");
    assert_eq!(damage(&mut cx, bear, Target::Player(YOU), 3, false), 0);
    assert!(prevention_effects(&cx).is_empty(), "used up by the event it prevented");
    assert_eq!(damage(&mut cx, bear, Target::Player(YOU), 2, false), 2, "the next damage from it is dealt");
    assert_eq!(cx.s().player(YOU).life, 17);
}

/// CR 616.1, 615.5: an effect that prevents all the damage but has more to do is not one whose order changes nothing - the
/// player dealt the damage orders it with another that prevents all of it. The one with more to do first prevents the 3,
/// which it deals to them; the other first leaves it nothing to prevent.
#[test]
fn prevent_all_with_more_to_do_is_ordered_with_another_prevent_all() {
    for (first, them) in [(0, 17), (1, 20)] {
        let Table { mut game, palm, bear, .. } = table();
        let mut cx = cx(&mut game);
        shield(&mut cx, palm, palm, REFRACT, Target::Player(YOU), Shield::All);
        shield(&mut cx, palm, palm, PLAIN, Target::Player(YOU), Shield::All);
        answered(&mut cx, &[Answer::Index(first)]);
        assert_eq!(damage(&mut cx, bear, Target::Player(YOU), 3, false), 0);
        assert_eq!(cx.cursor, 1, "the order was asked");
        assert_eq!(cx.s().player(YOU).life, 20);
        assert_eq!(cx.s().player(THEM).life, them);
    }
}

/// CR 609.7a, 400.7: only a chosen permanent spell is followed to the permanent it becomes; a chosen card that is put onto
/// the battlefield from a graveyard is a new object, and its damage is not the chosen source's.
#[test]
fn a_chosen_card_put_onto_the_battlefield_is_a_new_object() {
    let Table { mut game, palm, .. } = table();
    let card = game.cards.id_of(&BEAR);
    let dead = game.state.push_obj(Obj::new(card, THEM, Zone::graveyard(THEM)));
    game.state.zone_push(Zone::graveyard(THEM), dead);
    let mut cx = cx(&mut game);
    shield(&mut cx, palm, dead, DEFLECT, Target::Player(YOU), Shield::NextTime);
    let returned = move_to(&mut cx, dead, Zone::BATTLEFIELD);
    assert_ne!(returned, dead);
    assert_eq!(damage(&mut cx, returned, Target::Player(YOU), 3, false), 3);
    assert_eq!(cx.s().player(THEM).life, 20);
}

/// CR 609.7a: the sources that have left the zone they were in and are still choosable - one an object on the stack
/// targets, one a waiting prevention effect is about, one a waiting delayed triggered ability is about - and the command
/// zone's face-up objects, not its face-down ones.
#[test]
fn a_source_of_your_choice_may_be_an_object_that_has_left() {
    let Table { mut game, palm, .. } = table();
    let cards = game.cards;
    let put = |game: &mut Game, zone: Zone| {
        let id = game.state.push_obj(Obj::new(cards.id_of(&BEAR), THEM, zone));
        game.state.zone_push(zone, id);
        id
    };
    let (targeted, about, later) = (put(&mut game, Zone::BATTLEFIELD), put(&mut game, Zone::BATTLEFIELD), put(&mut game, Zone::BATTLEFIELD));
    let face_up = put(&mut game, Zone::COMMAND);
    let face_down = put(&mut game, Zone::COMMAND);
    game.state.update_obj(face_down, |o| o.face_down = true);
    let spell = game.state.push_obj(Obj::new(cards.id_of(&PALM), YOU, Zone::STACK));
    game.state.zone_push(Zone::STACK, spell);
    let mut cx = cx(&mut game);
    let item = crate::actions::stack_item(StackKind::Spell, spell, AbilityRef::spell(cards.id_of(&PALM)), YOU, &[Target::Object(targeted)]);
    cx.st().stack_push(item);
    shield(&mut cx, palm, about, PLAIN, Target::Object(about), Shield::All);
    let step = DelayedWhen::Step { step: Step::End, on_turn_of: None };
    cantrip_api::Game::delayed_trigger(&mut cx, step, spell, YOU, AbilityRef::delayed(cards.id_of(&PALM), ABOUT_A_CARD), Target::Object(later));
    assert_eq!(exile_all(&mut cx, &[targeted, about, later]).len(), 3);
    let sources = prevention::damage_sources(&cx);
    for (id, what) in [(targeted, "targeted"), (about, "an effect is about"), (later, "a delayed trigger is about"), (face_up, "face up")] {
        assert!(sources.contains(&id), "{what}");
    }
    assert!(!sources.contains(&face_down), "a face-down object in the command zone is not choosable");
}

/// CR 609.7a, 726.2: the monarch's triggered ability on the stack has no source to choose - what stands in for one is no object
/// of the game - and what it is about is still offered.
#[test]
fn an_ability_with_no_source_offers_none() {
    let Table { mut game, bear, .. } = table();
    let intrinsic = game.cards.intrinsic;
    let before = prevention::damage_sources(&game);
    let stand_in = game.state.push_obj(Obj::new(intrinsic, YOU, Zone::GONE));
    let ability = AbilityRef { card: intrinsic, index: cantrip_api::intrinsic::MONARCH_TAKEN };
    game.state.stack_push(crate::actions::stack_item(StackKind::Triggered, stand_in, ability, YOU, &[]));
    assert_eq!(prevention::damage_sources(&game), before);
    let gone = game.state.push_obj(Obj::new(game.state.obj(bear).card, THEM, Zone::GONE));
    game.state.stack_remove(0);
    game.state.stack_push(StackItem {
        subject: Target::Object(gone),
        ..crate::actions::stack_item(StackKind::Triggered, stand_in, ability, YOU, &[])
    });
    assert_eq!(prevention::damage_sources(&game), [&before[..], &[gone]].concat());
}

/// CR 609.7a, 603.7d: a waiting delayed triggered ability refers to its source - the resolved spell that made it, in a
/// graveyard now - only where its text names it ("At the beginning of the next end step, [this spell] deals 2 damage"); one
/// that says "return that card" refers to the card, not the spell.
#[test]
fn a_waiting_delayed_trigger_offers_its_source_only_where_it_names_it() {
    let Table { mut game, bear, .. } = table();
    let cards = game.cards;
    let resolved = |game: &mut Game| {
        let id = game.state.push_obj(Obj::new(cards.id_of(&PALM), YOU, Zone::graveyard(YOU)));
        game.state.zone_push(Zone::graveyard(YOU), id);
        id
    };
    let (silent, naming) = (resolved(&mut game), resolved(&mut game));
    let mut cx = cx(&mut game);
    let step = DelayedWhen::Step { step: Step::End, on_turn_of: None };
    let palm = cards.id_of(&PALM);
    cantrip_api::Game::delayed_trigger(&mut cx, step, silent, YOU, AbilityRef::delayed(palm, ABOUT_A_CARD), Target::Object(bear));
    cantrip_api::Game::delayed_trigger(&mut cx, step, naming, YOU, AbilityRef::delayed(palm, NAMING_ITSELF), Target::None);
    let sources = prevention::damage_sources(&cx);
    assert!(sources.contains(&bear), "what it is about");
    assert!(!sources.contains(&silent), "a source its text never names");
    assert!(sources.contains(&naming), "a source its text names");
}

/// CR 609.7a, 702.88a: the rules' own delayed abilities are read as a card's are. Rebound's "At the beginning of your next
/// upkeep, you may cast this card from exile" refers to the exiled card, which is offered while it waits; the untimely
/// cleanup sacrifice ("the controller of the permanent it became sacrifices it") refers to its permanent, not to the spell
/// that made it.
#[test]
fn the_rules_own_delayed_abilities_offer_their_source_only_where_they_name_it() {
    let Table { mut game, bear, .. } = table();
    let cards = game.cards;
    let put = |game: &mut Game, zone: Zone| {
        let id = game.state.push_obj(Obj::new(cards.id_of(&PALM), YOU, zone));
        game.state.zone_push(zone, id);
        id
    };
    let (rebounding, untimely) = (put(&mut game, Zone::exile(YOU)), put(&mut game, Zone::graveyard(YOU)));
    let waiting = |when, source, ability, subject| cantrip_state::Delayed { chosen: None,
        when,
        source,
        controller: YOU,
        ability,
        subject,
        members: cantrip_state::Span::default(),
        since: 0,
        acquired: Acquired::OWN,
        words: None,
        unless: None,
    };
    let upkeep = DelayedWhen::Step { step: Step::Upkeep, on_turn_of: Some(YOU) };
    let cleanup = DelayedWhen::Step { step: Step::Cleanup, on_turn_of: None };
    let sacrifice = AbilityRef { card: cards.intrinsic, index: cantrip_api::intrinsic::UNTIMELY_SACRIFICE };
    game.state.delayed_push(waiting(upkeep, rebounding, AbilityRef::rebound(cards.id_of(&PALM)), Target::None));
    game.state.delayed_push(waiting(cleanup, untimely, sacrifice, Target::Object(bear)));
    let sources = prevention::damage_sources(&game);
    assert!(sources.contains(&rebounding), "the exiled card rebound's waiting ability names");
    assert!(!sources.contains(&untimely), "the spell whose untimely sacrifice waits, which it never names");
    assert!(sources.contains(&bear), "the permanent the untimely sacrifice is about");
}

/// CR 609.7a: a waiting replacement effect - a regeneration shield's included (CR 701.19a) - refers to the object it is about,
/// even one that has left; and to its source only where its text names it.
#[test]
fn a_waiting_replacement_offers_what_it_is_about_and_a_source_it_names() {
    let Table { mut game, .. } = table();
    let cards = game.cards;
    let put = |game: &mut Game, card: &'static CardDef, zone: Zone| {
        let id = game.state.push_obj(Obj::new(cards.id_of(card), THEM, zone));
        game.state.zone_push(zone, id);
        id
    };
    let (replaced, regenerating) = (put(&mut game, &BEAR, Zone::BATTLEFIELD), put(&mut game, &BEAR, Zone::BATTLEFIELD));
    let (silent, naming, shielding) =
        (put(&mut game, &PALM, Zone::graveyard(THEM)), put(&mut game, &PALM, Zone::graveyard(THEM)), put(&mut game, &PALM, Zone::graveyard(THEM)));
    let mut cx = cx(&mut game);
    let palm = cards.id_of(&PALM);
    cantrip_api::Game::add_effect(&mut cx, silent, replaced, EffectKind::Replacement { card: palm, index: REPLACE_ABOUT, to: Target::None, into: Target::None, value: 0 }, Duration::EndOfTurn);
    cantrip_api::Game::add_effect(&mut cx, naming, replaced, EffectKind::Replacement { card: palm, index: REPLACE_NAMING, to: Target::None, into: Target::None, value: 0 }, Duration::EndOfTurn);
    cantrip_api::Game::add_effect(&mut cx, shielding, regenerating, EffectKind::RegenerationShield, Duration::EndOfTurn);
    assert_eq!(exile_all(&mut cx, &[replaced, regenerating]).len(), 2);
    let sources = prevention::damage_sources(&cx);
    for (id, what) in [(replaced, "a replacement is about"), (regenerating, "a regeneration shield is about"), (naming, "a source its text names")] {
        assert!(sources.contains(&id), "{what}");
    }
    for (id, what) in [(silent, "a source its text never names"), (shielding, "a regeneration shield's source")] {
        assert!(!sources.contains(&id), "{what}");
    }
}

/// Two cards that print the same prevention, the first beside another (Glittering Lion and Lynx, with a line of their own).
const fn warded(name: &'static str, preventions: &'static [PreventionDef]) -> CardDef {
    CardDef { name, types: TypeSet::of(&[CardType::Creature]), power: Some(3), toughness: Some(3), preventions, ..CardDef::BLANK }
}
static WARDED: CardDef = warded("Prevention Test Warded", &[prevention::ALL_DAMAGE_TO_THIS, prevention::ALL_DAMAGE_TO_YOU]);
static LIKE_WARDED: CardDef = warded("Prevention Test Like Warded", &[prevention::ALL_DAMAGE_TO_THIS]);

/// CR 113.10, 613.1f: `EffectKind::LosePrevention` takes the one static ability it names from the object it is about. Its other
/// prevention stays, another object with the ability keeps it, and every instance goes whichever card prints it (CR 113.10b).
#[test]
fn a_prevention_ability_lost_alone_leaves_the_others() {
    let cards: &'static CardTable = Box::leak(Box::new(CardTable::new([&BEAR, &WARDED, &LIKE_WARDED])));
    let mut game = Game::new(cards, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
    game.state.update_turn(|t| t.number = 1);
    let mut put = |card: &'static CardDef, owner: PlayerId| {
        let id = game.state.push_obj(Obj::new(cards.id_of(card), owner, Zone::BATTLEFIELD));
        game.state.zone_push(Zone::BATTLEFIELD, id);
        id
    };
    let (source, warded, twin, like) = (put(&BEAR, THEM), put(&WARDED, YOU), put(&WARDED, THEM), put(&LIKE_WARDED, YOU));
    let mut cx = cx(&mut game);
    let hit = |cx: &mut Cx, to: Target| damage(cx, source, to, 1, false);
    assert_eq!(hit(&mut cx, Target::Object(warded)), 0, "it has the ability");
    for lost in [warded, like] {
        let kind = EffectKind::LosePrevention { card: cards.id_of(&WARDED), index: 0 };
        cantrip_api::Game::add_effect(&mut cx, lost, lost, kind, Duration::EndOfTurn);
    }
    assert_eq!(hit(&mut cx, Target::Object(warded)), 1, "the ability is lost");
    assert_eq!(hit(&mut cx, Target::Player(YOU)), 0, "the other one is not");
    assert_eq!(hit(&mut cx, Target::Object(twin)), 0, "nor is another object's");
    assert_eq!(hit(&mut cx, Target::Object(like)), 1, "the same ability is lost whichever card prints it");
}
