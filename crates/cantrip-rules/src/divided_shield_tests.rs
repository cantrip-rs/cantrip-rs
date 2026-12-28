//! A shield of a number over several recipients ("the next 3 damage that a source of your choice would deal to you and/or
//! permanents you control", Refraction Trap): where one source's damage to them at one time is more than it has left, its
//! controller chooses how much of each is prevented, as that damage would be dealt (CR 615.7, the card's ruling of 2010-03-01).

use crate::ops::{damage, damage_together};
use crate::{Cx, Game, Setup};
use cantrip_api::*;
use cantrip_mechanics::prevention;

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);
const THIRD: PlayerId = PlayerId(2);

static BEAR: CardDef = CardDef {
    name: "Divided Shield Test Bear",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(9),
    ..CardDef::BLANK
};

fn to_a_permanent(_: &dyn Query, _: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if matches!(d.target, Target::Object(_)))
}

fn doubled(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::Damage(d) = proposal {
        d.amount *= 2;
    }
}

static DOUBLER: CardDef = CardDef {
    name: "Divided Shield Test Doubler",
    types: TypeSet::of(&[CardType::Enchantment]),
    replacements: &[replacement(ReplacementKind::Damage, to_a_permanent, doubled, "deals double that damage")],
    ..CardDef::BLANK
};

fn yours_from_chosen(q: &dyn Query, asker: &Asker, chosen: ObjectId, d: &DamageEvent) -> bool {
    prevention::by_chosen_source(q, chosen, d)
        && match d.target {
            Target::Player(player) => player == asker.controller,
            Target::Object(id) => q.controller(id) == asker.controller,
            Target::None | Target::Ability(_) => false,
        }
}

/// Life its controller gains, of all that was prevented, and 100 for each time it is told: a `then` run twice shows.
fn count(_: &mut dyn cantrip_api::Game, asker: &Asker, _: ObjectId, prevented: &[Prevented]) -> Vec<Together> {
    vec![Together::Life { player: asker.controller, amount: 100 + Prevented::total(prevented) as i32 }]
}

static TRAP: CardDef = CardDef {
    name: "Divided Shield Test Trap",
    types: TypeSet::of(&[CardType::Instant]),
    granted_preventions: &[
        GrantedPreventionDef { applies: yours_from_chosen, ..prevention::FROM_CHOSEN_SOURCE },
        GrantedPreventionDef { applies: yours_from_chosen, then: Some(PreventionThen::IfPrevented(count)), ..prevention::FROM_CHOSEN_SOURCE },
        prevention::ANY_DAMAGE,
    ],
    ..CardDef::BLANK
};

const DIVIDED: u8 = 0;
const DIVIDED_THEN: u8 = 1;
const ORDINARY: u8 = 2;

struct Table {
    game: Game,
    /// THEM's creature, the source chosen, and another of theirs.
    source: ObjectId,
    other: ObjectId,
    /// Two creatures YOU control; `borrowed` is owned by THIRD.
    mine: ObjectId,
    borrowed: ObjectId,
}

fn table(doubler: bool) -> Table {
    let cards: &'static CardTable = Box::leak(Box::new(CardTable::new([&BEAR, &DOUBLER, &TRAP])));
    let mut game = Game::new(cards, &Setup { decks: vec![Vec::new(); 3], ..Default::default() });
    // Turn 1: no turn of the game is one in which damage can't be prevented (`no_prevention_turn` starts at 0).
    game.state.update_turn(|t| {
        t.number = 1;
        t.active = THEM;
    });
    let put = |game: &mut Game, card: &'static CardDef, owner: PlayerId, controller: PlayerId| {
        let mut obj = Obj::new(cards.id_of(card), owner, Zone::BATTLEFIELD);
        obj.controller = controller;
        let id = game.state.push_obj(obj);
        game.state.zone_push(Zone::BATTLEFIELD, id);
        id
    };
    let source = put(&mut game, &BEAR, THEM, THEM);
    let other = put(&mut game, &BEAR, THEM, THEM);
    let mine = put(&mut game, &BEAR, YOU, YOU);
    let borrowed = put(&mut game, &BEAR, THIRD, YOU);
    if doubler {
        put(&mut game, &DOUBLER, THEM, THEM);
    }
    Table { game, source, other, mine, borrowed }
}

/// A run whose questions are answered in advance.
fn cx<'a>(game: &'a mut Game, answers: &[Answer]) -> Cx<'a> {
    let frame = game.state.agenda.len();
    game.state.frame_push(cantrip_state::Frame::new(cantrip_state::FrameKind::BeginStep));
    game.state.update_frame(frame, |f| f.answers.extend(answers.iter().map(|a| (None, a.clone()))));
    Cx { g: game, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

/// The Trap's `index`th effect, made by `player`, about `affected`.
fn shield(cx: &mut Cx, player: PlayerId, affected: ObjectId, index: u8, to: Target, n: u32) {
    let card = cx.cards().id_of(&TRAP);
    let trap = cx.st().push_obj(Obj::new(card, player, Zone::graveyard(player)));
    cx.st().zone_push(Zone::graveyard(player), trap);
    cantrip_api::Game::add_effect(cx, trap, affected, EffectKind::Prevention { card, index, to, shield: Shield::Next(n) }, Duration::EndOfTurn);
}

fn left(cx: &Cx) -> Vec<u32> {
    cx.s().effects.iter().filter_map(|e| match e.kind {
        EffectKind::Prevention { shield: Shield::Next(n), .. } => Some(n),
        _ => None,
    }).collect()
}

const ME: Target = Target::Player(YOU);

/// Every split of the shield is the player's to choose, in one question about the permanent: the rest is for the player.
#[test]
fn every_split_between_a_permanent_and_its_controller() {
    for n in 0..=3 {
        let Table { mut game, source, mine, .. } = table(false);
        let mut cx = cx(&mut game, &[Answer::Announce(n)]);
        shield(&mut cx, YOU, source, DIVIDED_THEN, Target::None, 3);
        assert_eq!(damage_together(&mut cx, &[(source, ME, 4), (source, Target::Object(mine), 4)]), [1 + n, 4 - n]);
        assert_eq!(cx.cursor, 1);
        assert_eq!(cx.s().player(YOU).life, 20 - 1 - n as i32 + 103, "the rest of the effect once, told of all 3");
        assert!(left(&cx).is_empty());
    }
}

#[test]
fn three_recipients_are_asked_about_until_nothing_is_left_to_choose() {
    for (answers, dealt) in [(&[1, 1][..], [3, 3, 3]), (&[0, 2], [4, 2, 3]), (&[3], [1, 4, 4])] {
        let Table { mut game, source, mine, borrowed, .. } = table(false);
        let answers: Vec<Answer> = answers.iter().map(|&n| Answer::Announce(n)).collect();
        let mut cx = cx(&mut game, &answers);
        shield(&mut cx, YOU, source, DIVIDED, Target::None, 3);
        let hits = [(source, Target::Object(mine), 4), (source, Target::Object(borrowed), 4), (source, ME, 4)];
        assert_eq!(damage_together(&mut cx, &hits), dealt);
        assert_eq!(cx.cursor, answers.len());
    }
}

#[test]
fn nothing_is_asked_when_all_is_covered_or_one_recipient_is_hit() {
    let Table { mut game, source, other, mine, .. } = table(false);
    let mut cx = cx(&mut game, &[]);
    shield(&mut cx, YOU, source, DIVIDED, Target::None, 3);
    assert_eq!(damage_together(&mut cx, &[(source, Target::Object(mine), 1), (source, ME, 1)]), [0, 0]);
    assert_eq!(left(&cx), [1]);
    assert_eq!(damage_together(&mut cx, &[(source, Target::Object(other), 4), (source, ME, 4), (other, ME, 1)]), [4, 3, 1]);
    assert_eq!(cx.cursor, 0);
}

#[test]
fn what_is_left_of_a_shield_partly_used_is_divided() {
    let Table { mut game, source, mine, .. } = table(false);
    let mut cx = cx(&mut game, &[Answer::Announce(0)]);
    shield(&mut cx, YOU, source, DIVIDED, Target::None, 3);
    assert_eq!(damage(&mut cx, source, ME, 2, false), 0);
    assert_eq!(damage_together(&mut cx, &[(source, Target::Object(mine), 1), (source, ME, 1)]), [1, 0]);
    assert_eq!(cx.cursor, 1);
}

/// The amounts divided are those the shield meets (CR 616.1): doubled before it, the damage is more than it covers, though
/// the assignments were not; doubled after it, nothing is left to double.
#[test]
fn a_replacement_before_the_shield_changes_what_is_divided() {
    for (answers, dealt) in [
        (vec![Answer::Index(0), Answer::Announce(1)], [1, 0]),
        (vec![Answer::Index(0), Answer::Announce(2)], [0, 1]),
        (vec![Answer::Index(1)], [0, 0]),
    ] {
        let Table { mut game, source, mine, .. } = table(true);
        let mut cx = cx(&mut game, &answers);
        shield(&mut cx, YOU, source, DIVIDED, Target::None, 3);
        assert_eq!(damage_together(&mut cx, &[(source, Target::Object(mine), 1), (source, ME, 2)]), dealt);
        assert_eq!(cx.cursor, answers.len());
    }
    // Before the doubling, the permanent's share is of the damage undoubled.
    let Table { mut game, source, mine, .. } = table(true);
    let mut cx = cx(&mut game, &[Answer::Index(1), Answer::Announce(2)]);
    shield(&mut cx, YOU, source, DIVIDED, Target::None, 3);
    assert_eq!(damage_together(&mut cx, &[(source, Target::Object(mine), 3), (source, ME, 2)]), [2, 1]);
}

#[test]
fn an_ordinary_shield_on_one_recipient_comes_before_or_after() {
    for (answers, dealt, rest) in [
        (vec![Answer::Index(1), Answer::Announce(0)], [1, 0], vec![]),
        (vec![Answer::Index(0), Answer::Announce(0)], [1, 0], vec![]),
        (vec![Answer::Index(0), Answer::Announce(2)], [0, 2], vec![1]),
    ] {
        let Table { mut game, source, mine, .. } = table(false);
        let mut cx = cx(&mut game, &answers);
        shield(&mut cx, YOU, source, DIVIDED, Target::None, 3);
        shield(&mut cx, YOU, mine, ORDINARY, Target::Object(mine), 1);
        assert_eq!(damage_together(&mut cx, &[(source, Target::Object(mine), 2), (source, ME, 3)]), dealt);
        assert_eq!(cx.cursor, answers.len());
        assert_eq!(left(&cx), rest);
    }
}

/// Another source hits the shielded permanent too: which source's damage its ordinary shield prevents is chosen first (CR
/// 615.7), though the shields could cover all of it if the divided one gave it enough, and holds while the other is divided.
#[test]
fn another_sources_damage_keeps_its_place_at_an_ordinary_shield() {
    for (first, answers, dealt) in [
        (1, vec![Answer::Announce(3)], [0, 3, 0]),
        (0, vec![Answer::Index(0), Answer::Announce(2)], [0, 2, 1]),
    ] {
        let Table { mut game, source, other, mine, .. } = table(false);
        let mut all = vec![Answer::Cards(vec![[source, other][first]])];
        all.extend(answers);
        let mut cx = cx(&mut game, &all);
        shield(&mut cx, YOU, source, DIVIDED, Target::None, 3);
        shield(&mut cx, YOU, mine, ORDINARY, Target::Object(mine), 1);
        let hits = [(source, Target::Object(mine), 3), (source, ME, 3), (other, Target::Object(mine), 1)];
        assert_eq!(damage_together(&mut cx, &hits), dealt);
        assert_eq!(cx.cursor, all.len());
    }
}

#[test]
fn two_shields_of_one_player_are_each_divided() {
    let Table { mut game, source, mine, .. } = table(false);
    let answers = [Answer::Index(0), Answer::Index(0), Answer::Announce(0), Answer::Announce(2)];
    let mut cx = cx(&mut game, &answers);
    shield(&mut cx, YOU, source, DIVIDED, Target::None, 3);
    shield(&mut cx, YOU, source, DIVIDED, Target::None, 3);
    assert_eq!(damage_together(&mut cx, &[(source, Target::Object(mine), 4), (source, ME, 4)]), [2, 0]);
    assert_eq!(cx.cursor, answers.len());
    assert!(left(&cx).is_empty());
}

/// Each recipient's damage meets the two in another order (CR 616.1): whatever was kept back for the others and not needed
/// is prevented all the same, so the two prevent 6 of the 8.
#[test]
fn two_shields_met_in_different_orders_still_prevent_all_they_can() {
    let Table { mut game, source, mine, .. } = table(false);
    let answers = [Answer::Index(0), Answer::Index(1), Answer::Announce(0), Answer::Announce(0)];
    let mut cx = cx(&mut game, &answers);
    shield(&mut cx, YOU, source, DIVIDED, Target::None, 3);
    shield(&mut cx, YOU, source, DIVIDED, Target::None, 3);
    assert_eq!(damage_together(&mut cx, &[(source, Target::Object(mine), 4), (source, ME, 4)]), [2, 0]);
    assert_eq!(cx.cursor, answers.len());
    assert!(left(&cx).is_empty());
}

/// Two players' shields: each divides their own, the active player first (CR 101.4), whatever order the damage is listed in.
#[test]
fn each_player_divides_their_own_in_turn_order() {
    let Table { mut game, source, other, mine, .. } = table(false);
    let mut cx = cx(&mut game, &[Answer::Announce(1), Answer::Announce(2)]);
    shield(&mut cx, YOU, source, DIVIDED, Target::None, 3);
    shield(&mut cx, THEM, source, DIVIDED, Target::None, 3);
    let hits = [(source, Target::Object(mine), 4), (source, ME, 4), (source, Target::Object(other), 4), (source, Target::Player(THEM), 4)];
    assert_eq!(damage_together(&mut cx, &hits), [2, 3, 3, 2], "THEM, whose turn it is, answered 1");
    assert_eq!(cx.cursor, 2);
}

/// A recipient that leaves with its owner as the question is asked (CR 800.4a) takes no part of the shield.
#[test]
fn a_recipient_that_leaves_takes_no_share() {
    let Table { mut game, source, mine, borrowed, .. } = table(false);
    let mut cx = cx(&mut game, &[Answer::Announce(1)]);
    let frame = cx.frame;
    cx.st().update_frame(frame, |f| f.conceded.push((0, 0, THIRD)));
    shield(&mut cx, YOU, source, DIVIDED, Target::None, 3);
    let hits = [(source, Target::Object(borrowed), 4), (source, Target::Object(mine), 4), (source, ME, 4)];
    assert_eq!(damage_together(&mut cx, &hits), [0, 3, 2]);
    assert!(cx.s().player(THIRD).lost);
    assert_eq!(cx.cursor, 1);
}
