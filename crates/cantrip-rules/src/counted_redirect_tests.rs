//! "The next N damage that would be dealt to ... this turn is dealt to ... instead" (CR 614.9, `GrantedReplacementDef::counted`):
//! the effect redirects N damage in all, however many events that takes, and what is more than it has left is dealt as it would
//! have been. And of the redirections of all the damage that come with several recipients or sources (`redirection_first`, CR 616.1).

use crate::ops::{damage, damage_together};
use crate::{Cx, Game, Setup};
use cantrip_api::*;
use cantrip_mechanics::prevention;

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);
const ME: Target = Target::Player(YOU);

static BEAR: CardDef = CardDef {
    name: "Counted Redirect Test Bear",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(20),
    ..CardDef::BLANK
};

static STONE: CardDef = CardDef { name: "Counted Redirect Test Stone", types: TypeSet::of(&[CardType::Artifact]), ..CardDef::BLANK };

fn to_whom_it_names(_: &dyn Query, _: &Asker, _: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(_))
}

fn elsewhere(q: &dyn Query, _: &Asker, _: ObjectId, proposal: &mut Proposal) {
    if let Proposal::Damage(d) = proposal {
        d.target = q.redirected_to();
    }
}

fn yours_from_chosen(q: &dyn Query, asker: &Asker, chosen: ObjectId, d: &DamageEvent) -> bool {
    prevention::by_chosen_source(q, chosen, d)
        && match d.target {
            Target::Player(player) => player == asker.controller,
            Target::Object(id) => q.controller(id) == asker.controller,
            Target::None | Target::Ability(_) => false,
        }
}

fn yours(q: &dyn Query, asker: &Asker, chosen: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if yours_from_chosen(q, asker, chosen, d))
}

fn all_yours(q: &dyn Query, asker: &Asker, _: ObjectId, proposal: &Proposal) -> bool {
    let Proposal::Damage(d) = proposal else { return false };
    d.target != q.redirected_to()
        && match d.target {
            Target::Player(player) => player == asker.controller,
            Target::Object(id) => q.controller(id) == asker.controller,
            Target::None | Target::Ability(_) => false,
        }
}

static SHIFT: CardDef = CardDef {
    name: "Counted Redirect Test Shift",
    types: TypeSet::of(&[CardType::Instant]),
    granted_replacements: &[
        granted_replacement(ReplacementKind::Damage, to_whom_it_names, elsewhere, "redirect it").counted(),
        granted_replacement(ReplacementKind::Damage, yours, elsewhere, "redirect it").counted(),
        granted_replacement(ReplacementKind::Damage, to_whom_it_names, elsewhere, "redirect all of it"),
        granted_replacement(ReplacementKind::Damage, all_yours, elsewhere, "redirect all of it"),
    ],
    granted_preventions: &[prevention::ANY_DAMAGE],
    ..CardDef::BLANK
};

const NAMED: u8 = 0;
const YOURS: u8 = 1;
/// Of all the damage, uncounted: to the recipient it names, and to you and your permanents but the one it is dealt to instead.
const ALL_NAMED: u8 = 2;
const ALL_YOURS: u8 = 3;

struct Table {
    game: Game,
    /// THEM's creatures.
    source: ObjectId,
    other: ObjectId,
    /// YOUR creatures, and an artifact.
    mine: ObjectId,
    second: ObjectId,
    stone: ObjectId,
}

fn table() -> Table {
    let cards: &'static CardTable = Box::leak(Box::new(CardTable::new([&BEAR, &STONE, &SHIFT])));
    let mut game = Game::new(cards, &Setup { decks: vec![Vec::new(); 2], ..Default::default() });
    // Turn 1: no turn of the game is one in which damage can't be prevented (`no_prevention_turn` starts at 0).
    game.state.update_turn(|t| {
        t.number = 1;
        t.active = THEM;
    });
    let put = |game: &mut Game, card: &'static CardDef, owner: PlayerId| {
        let id = game.state.push_obj(Obj::new(cards.id_of(card), owner, Zone::BATTLEFIELD));
        game.state.zone_push(Zone::BATTLEFIELD, id);
        id
    };
    let (source, other) = (put(&mut game, &BEAR, THEM), put(&mut game, &BEAR, THEM));
    let (mine, second) = (put(&mut game, &BEAR, YOU), put(&mut game, &BEAR, YOU));
    let stone = put(&mut game, &STONE, YOU);
    Table { game, source, other, mine, second, stone }
}

/// A run whose questions are answered in advance.
fn cx<'a>(game: &'a mut Game, answers: &[Answer]) -> Cx<'a> {
    let frame = game.state.agenda.len();
    game.state.frame_push(cantrip_state::Frame::new(cantrip_state::FrameKind::BeginStep));
    game.state.update_frame(frame, |f| f.answers.extend(answers.iter().map(|a| (None, a.clone()))));
    Cx { g: game, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

/// YOUR effect: the next `n` damage that would be dealt to `to` - or, of the definition `YOURS`, by `affected` to you and yours -
/// is dealt to `into` instead.
fn redirect(cx: &mut Cx, index: u8, affected: ObjectId, to: Target, into: Target, value: u32) {
    let card = cx.cards().id_of(&SHIFT);
    let shift = cx.st().push_obj(Obj::new(card, YOU, Zone::graveyard(YOU)));
    cx.st().zone_push(Zone::graveyard(YOU), shift);
    cantrip_api::Game::add_effect(cx, shift, affected, EffectKind::Replacement { card, index, to, into, value }, Duration::EndOfTurn);
}

fn left(cx: &Cx) -> Vec<u32> {
    cx.s().effects.iter().filter(|e| matches!(e.kind, EffectKind::Replacement { .. })).map(|e| e.kind.replacement_value()).collect()
}

fn marked(cx: &Cx, id: ObjectId) -> u32 {
    cx.s().obj(id).damage as u32
}

fn lost(cx: &Cx) -> i32 {
    20 - cx.s().player(YOU).life
}

/// All damage dealt: its source, recipient and amount, and whether it is combat damage.
fn dealt(cx: &Cx) -> Vec<(ObjectId, Target, u32, bool)> {
    cx.g.log.iter().filter_map(|r| DamageDealt::of(&r.event)).map(|d| (d.source, d.target, d.amount, d.combat)).collect()
}

#[test]
fn a_larger_event_is_split_and_the_effect_ends() {
    let Table { mut game, source, mine, .. } = table();
    let mut cx = cx(&mut game, &[]);
    redirect(&mut cx, NAMED, mine, ME, Target::Object(mine), 3);
    damage(&mut cx, source, ME, 5, false);
    assert_eq!((lost(&cx), marked(&cx, mine)), (2, 3));
    assert!(left(&cx).is_empty());
    damage(&mut cx, source, ME, 1, false);
    assert_eq!((lost(&cx), marked(&cx, mine)), (3, 3));
}

#[test]
fn it_is_spent_across_several_events() {
    let Table { mut game, source, other, mine, .. } = table();
    let mut cx = cx(&mut game, &[]);
    redirect(&mut cx, NAMED, mine, ME, Target::Object(mine), 3);
    damage(&mut cx, source, ME, 1, false);
    assert_eq!((lost(&cx), marked(&cx, mine), left(&cx)), (0, 1, vec![2]));
    damage(&mut cx, other, ME, 1, false);
    assert_eq!((lost(&cx), marked(&cx, mine), left(&cx)), (0, 2, vec![1]));
    damage(&mut cx, source, ME, 1, false);
    assert_eq!((lost(&cx), marked(&cx, mine)), (0, 3));
    assert!(left(&cx).is_empty(), "exactly used up");
}

/// It takes N of all the damage dealt at once, and the player the damage would be dealt to says which source's comes first (CR
/// 616.1, as for a prevention shield, 615.7).
#[test]
fn of_two_sources_at_once_the_player_dealt_damage_chooses_whose_comes_first() {
    // Of the 3 from the first, 1 or 2; of the 1 from the other, 1.
    for (first, share, by) in [(0, Some(2), [2, 0]), (0, Some(1), [1, 1]), (1, None, [1, 1])] {
        let Table { mut game, source, other, mine, .. } = table();
        let answers: Vec<Answer> = std::iter::once(Answer::Cards(vec![[source, other][first]])).chain(share.map(Answer::Announce)).collect();
        let mut cx = cx(&mut game, &answers);
        redirect(&mut cx, NAMED, mine, ME, Target::Object(mine), 2);
        damage_together(&mut cx, &[(source, ME, 3), (other, ME, 1)]);
        assert_eq!(cx.cursor, answers.len());
        assert_eq!((lost(&cx), marked(&cx, mine)), (2, 2));
        let redirected = |from| dealt(&cx).iter().filter(|d| (d.0, d.1) == (from, Target::Object(mine))).map(|d| d.2).sum::<u32>();
        assert_eq!([redirected(source), redirected(other)], by);
    }
}

/// "If Outrider en-Kor's ability has resolved more than once that turn, you may choose a different source for each redirection
/// effect" (its ruling of 2021-03-19): two of four take one source's damage and two the other's, in any order.
#[test]
fn a_different_source_is_chosen_for_each_effect() {
    let Table { mut game, source, other, mine, second, .. } = table();
    let [a, b] = [source, other].map(|id| Answer::Cards(vec![id]));
    // A source, and which of the effects left takes of its damage, until one is left.
    let which = Answer::Index(0);
    let mut cx = cx(&mut game, &[a.clone(), which.clone(), b.clone(), which.clone(), a, which, b]);
    for _ in 0..4 {
        redirect(&mut cx, NAMED, mine, Target::Object(mine), Target::Object(second), 1);
    }
    damage_together(&mut cx, &[(source, Target::Object(mine), 3), (other, Target::Object(mine), 3)]);
    assert_eq!((cx.cursor, marked(&cx, mine), marked(&cx, second)), (7, 2, 4));
    let to_second = |from| dealt(&cx).iter().filter(|d| (d.0, d.1) == (from, Target::Object(second))).map(|d| d.2).sum::<u32>();
    assert_eq!([to_second(source), to_second(other)], [2, 2]);
    assert!(left(&cx).is_empty());
}

/// A shield of 3 prevents 1 of one source's 2 damage and 2 of the other's 3: each 1 damage is chosen (CR 615.7).
#[test]
fn a_prevention_shield_takes_some_of_each_sources_damage() {
    let Table { mut game, source, other, mine, .. } = table();
    let mut cx = cx(&mut game, &[Answer::Cards(vec![source]), Answer::Announce(1)]);
    let card = cx.cards().id_of(&SHIFT);
    let kind = EffectKind::Prevention { card, index: 0, to: ME, shield: Shield::Next(3) };
    cantrip_api::Game::add_effect(&mut cx, mine, mine, kind, Duration::EndOfTurn);
    damage_together(&mut cx, &[(source, ME, 2), (other, ME, 3)]);
    assert_eq!((cx.cursor, lost(&cx)), (2, 2));
    let from = |id| dealt(&cx).iter().filter(|d| d.0 == id).map(|d| d.2).sum::<u32>();
    assert_eq!([from(source), from(other)], [1, 1]);
}

#[test]
fn nothing_is_asked_where_it_covers_them_all() {
    let Table { mut game, source, other, mine, .. } = table();
    let mut cx = cx(&mut game, &[]);
    redirect(&mut cx, NAMED, mine, ME, Target::Object(mine), 4);
    damage_together(&mut cx, &[(source, ME, 3), (other, ME, 1)]);
    assert_eq!((cx.cursor, lost(&cx), marked(&cx, mine)), (0, 0, 4));
}

/// One effect over several recipients ("to you and/or permanents you control") is divided among them as its controller says.
#[test]
fn it_is_divided_among_the_recipients_its_controller_chooses() {
    for n in 0..=2 {
        let Table { mut game, source, other, mine, .. } = table();
        let mut cx = cx(&mut game, &[Answer::Announce(n)]);
        redirect(&mut cx, YOURS, source, Target::None, Target::Object(other), 2);
        damage_together(&mut cx, &[(source, ME, 3), (source, Target::Object(mine), 3)]);
        assert_eq!(cx.cursor, 1);
        assert_eq!((marked(&cx, mine), lost(&cx), marked(&cx, other)), (3 - n, 1 + n as i32, 2));
        assert!(left(&cx).is_empty());
    }
}

/// Damage one effect has redirected is not redirected by it again (CR 614.5): two that name each other's recipients each move
/// it once.
#[test]
fn two_that_name_each_other_do_not_loop() {
    let Table { mut game, source, mine, second, .. } = table();
    let mut cx = cx(&mut game, &[]);
    redirect(&mut cx, NAMED, mine, Target::Object(mine), Target::Object(second), 2);
    redirect(&mut cx, NAMED, second, Target::Object(second), Target::Object(mine), 2);
    damage(&mut cx, source, Target::Object(mine), 3, false);
    assert_eq!((marked(&cx, mine), marked(&cx, second)), (3, 0), "2 went there and came back");
    assert!(left(&cx).is_empty());
}

/// Two on one creature are two effects: each redirects its own number.
#[test]
fn two_on_one_recipient_add_up() {
    let Table { mut game, source, mine, second, .. } = table();
    let mut cx = cx(&mut game, &[Answer::Index(0)]);
    for _ in 0..2 {
        redirect(&mut cx, NAMED, mine, Target::Object(mine), Target::Object(second), 1);
    }
    damage(&mut cx, source, Target::Object(mine), 3, false);
    assert_eq!((marked(&cx, mine), marked(&cx, second)), (1, 2));
}

/// CR 614.9: a recipient that can't be dealt damage as the event happens makes the effect do nothing, and it is not spent.
#[test]
fn a_recipient_that_can_take_no_damage_redirects_none() {
    let Table { mut game, source, mine, stone, .. } = table();
    let mut cx = cx(&mut game, &[]);
    redirect(&mut cx, NAMED, mine, ME, Target::Object(stone), 2);
    damage(&mut cx, source, ME, 3, false);
    assert_eq!((lost(&cx), marked(&cx, stone), left(&cx)), (3, 0, vec![2]));
}

#[test]
fn the_next_0_damage_is_none() {
    let Table { mut game, source, mine, .. } = table();
    let mut cx = cx(&mut game, &[]);
    redirect(&mut cx, NAMED, mine, ME, Target::Object(mine), 0);
    damage(&mut cx, source, ME, 3, false);
    assert_eq!((lost(&cx), marked(&cx, mine)), (3, 0));
}

/// A shield (asked of first) and a redirection both apply to the damage: its recipient says which comes first (CR 616.1), and what the
/// first takes the other does not.
#[test]
fn a_prevention_shield_comes_before_or_after() {
    for (first, dealt) in [(0, (0, 1)), (1, (0, 2))] {
        let Table { mut game, source, mine, .. } = table();
        let mut cx = cx(&mut game, &[Answer::Index(first)]);
        redirect(&mut cx, NAMED, mine, ME, Target::Object(mine), 2);
        let card = cx.cards().id_of(&SHIFT);
        let kind = EffectKind::Prevention { card, index: 0, to: ME, shield: Shield::Next(2) };
        cantrip_api::Game::add_effect(&mut cx, mine, mine, kind, Duration::EndOfTurn);
        damage(&mut cx, source, ME, 3, false);
        assert_eq!(cx.cursor, 1);
        assert_eq!((lost(&cx), marked(&cx, mine)), dealt);
    }
}

/// Redirected damage has the same source and is the same kind of damage: combat damage stays combat damage.
#[test]
fn it_stays_combat_damage_from_its_source() {
    let Table { mut game, source, mine, .. } = table();
    let mut cx = cx(&mut game, &[]);
    redirect(&mut cx, NAMED, mine, ME, Target::Object(mine), 1);
    damage(&mut cx, source, ME, 2, true);
    let dealt = dealt(&cx);
    assert_eq!(dealt.len(), 2);
    assert!(dealt.contains(&(source, ME, 1, true)) && dealt.contains(&(source, Target::Object(mine), 1, true)), "{dealt:?}");
}

/// Damage that can't be prevented (CR 615.12) can be dealt to another recipient all the same: a shield takes none of it, and
/// neither is asked about.
#[test]
fn damage_that_cant_be_prevented_is_redirected() {
    let Table { mut game, source, mine, .. } = table();
    game.state.update_turn(|t| t.no_prevention_turn = t.number);
    let mut cx = cx(&mut game, &[]);
    redirect(&mut cx, NAMED, mine, ME, Target::Object(mine), 2);
    let card = cx.cards().id_of(&SHIFT);
    let kind = EffectKind::Prevention { card, index: 0, to: ME, shield: Shield::Next(2) };
    cantrip_api::Game::add_effect(&mut cx, mine, mine, kind, Duration::EndOfTurn);
    damage(&mut cx, source, ME, 3, false);
    assert_eq!(cx.cursor, 0);
    assert_eq!((lost(&cx), marked(&cx, mine)), (1, 2));
    assert!(left(&cx).is_empty());
}

/// Two redirections of all the damage dealt a player: they choose one for all that is dealt at once, whatever its sources
/// ("you can't divide ... combat damage dealt by multiple creatures simultaneously", Pariah, 2024-04-12), and choose anew the
/// next time.
#[test]
fn one_of_two_redirections_takes_all_the_damage_dealt_at_once() {
    let Table { mut game, source, other, mine, second, .. } = table();
    let mut cx = cx(&mut game, &[Answer::Index(1), Answer::Index(0)]);
    redirect(&mut cx, ALL_NAMED, mine, ME, Target::Object(mine), 0);
    redirect(&mut cx, ALL_NAMED, second, ME, Target::Object(second), 0);
    damage_together(&mut cx, &[(source, ME, 3), (other, ME, 1)]);
    assert_eq!(cx.cursor, 1, "asked once");
    let on = [marked(&cx, mine), marked(&cx, second)];
    assert!(on == [4, 0] || on == [0, 4], "{on:?}");
    damage_together(&mut cx, &[(source, ME, 3), (other, ME, 1)]);
    assert_eq!((cx.cursor, lost(&cx), marked(&cx, mine), marked(&cx, second)), (2, 0, 4, 4));
}

/// Two that are about each other's recipients (Gideon's Sacrifice, 2019-05-03: "you can't split the damage between them"): what
/// is dealt a chosen permanent itself goes with the rest, the player dealt some of it or not, whichever comes first.
#[test]
fn two_redirections_about_each_others_recipients_send_it_all_to_one() {
    for with_you in [false, true] {
        let mut ends = Vec::new();
        for first in 0..2 {
            let Table { mut game, source, other, mine, second, .. } = table();
            let mut cx = cx(&mut game, &[Answer::Index(first)]);
            redirect(&mut cx, ALL_YOURS, mine, Target::None, Target::Object(mine), 0);
            redirect(&mut cx, ALL_YOURS, second, Target::None, Target::Object(second), 0);
            let mut hits = vec![(source, Target::Object(mine), 2), (other, Target::Object(second), 3)];
            if with_you {
                hits.push((source, ME, 1));
            }
            let all = if with_you { 6 } else { 5 };
            damage_together(&mut cx, &hits);
            assert_eq!((cx.cursor, lost(&cx)), (1, 0));
            let on = [marked(&cx, mine), marked(&cx, second)];
            assert!(on == [all, 0] || on == [0, all], "{on:?}");
            ends.push(on);
        }
        assert_ne!(ends[0], ends[1], "the choice decides which");
    }
}

/// Redirections that have nothing to do with each other are asked about no more than before.
#[test]
fn unrelated_redirections_are_not_asked_about() {
    let Table { mut game, source, other, mine, second, .. } = table();
    let mut cx = cx(&mut game, &[]);
    redirect(&mut cx, ALL_NAMED, mine, ME, Target::Object(mine), 0);
    redirect(&mut cx, ALL_NAMED, second, Target::Object(second), Target::Object(other), 0);
    damage_together(&mut cx, &[(source, ME, 3), (other, Target::Object(second), 1)]);
    assert_eq!((cx.cursor, lost(&cx), marked(&cx, mine), marked(&cx, second), marked(&cx, other)), (0, 0, 3, 0, 1));
}
