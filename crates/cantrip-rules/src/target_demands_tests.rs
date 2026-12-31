//! "While an opponent is choosing targets ... that player must choose at least one Flagbearer on the battlefield if able"
//! (`CardDef::target_demands`, CR 601.2c, 602.2b), over test cards. What may be announced is checked against the rule itself: every
//! announcement there is in the same position without the ability is found by walking the questions, and of those the ones left are the
//! ones no other announcement, of the same modes and spliced cards and with as many targets in each slot, obeys more demands than.
use std::collections::{BTreeMap, HashSet};

use crate::validate::{check, first_obliged_answer, target_verdict};
use crate::{Game, Setup};
use cantrip_api::*;
use cantrip_mechanics::select::DIFFERENT_POWERS;
use cantrip_mechanics::targets::{ANY, FLAGBEARERS_FIRST};
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);
const THIRD: PlayerId = PlayerId(2);

fn on_battlefield(q: &dyn Query, t: Target, is: CardType) -> bool {
    matches!(t, Target::Object(id) if q.obj(id).zone.is(ZoneKind::Battlefield) && q.chars(id).is(is))
}
fn creature(q: &dyn Query, _: &Asker, t: Target) -> bool {
    on_battlefield(q, t, CardType::Creature)
}
fn artifact(q: &dyn Query, _: &Asker, t: Target) -> bool {
    on_battlefield(q, t, CardType::Artifact)
}
fn either(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    creature(q, asker, t) || artifact(q, asker, t)
}
fn your_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    creature(q, asker, t) && matches!(t, Target::Object(id) if q.obj(id).controller == asker.controller)
}
/// "Another target creature": not the one an earlier slot chose.
fn another_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    creature(q, asker, t) && !q.chosen_targets().contains(&t)
}
/// "Another target creature you control", asking what was chosen before whose it is.
fn another_of_yours(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    another_creature(q, asker, t) && your_creature(q, asker, t)
}
/// "Target creature its controller controls": of the first slot's target.
fn same_controllers_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let Some(&Target::Object(first)) = q.chosen_targets().first() else { return false };
    another_creature(q, asker, t) && matches!(t, Target::Object(id) if q.obj(id).controller == q.obj(first).controller)
}
fn the_slots_opponents(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if q.obj(id).zone.is(ZoneKind::Battlefield) && Some(q.obj(id).controller) == q.slot_opponent())
}
fn nothing(_: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> {
    Ok(())
}
fn an_artifact(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Artifact)
}

const CREATURE: CardDef = CardDef { types: TypeSet::of(&[CardType::Creature]), toughness: Some(4), ..CardDef::BLANK };
static FILLER: CardDef = CardDef { name: "Demand Test Filler", types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };
static BEAR: CardDef = CardDef { name: "Demand Test Bear", power: Some(2), ..CREATURE };
static OGRE: CardDef = CardDef { name: "Demand Test Ogre", power: Some(3), ..CREATURE };
static STONE: CardDef = CardDef { name: "Demand Test Stone", types: TypeSet::of(&[CardType::Artifact]), ..CardDef::BLANK };
/// A Flagbearer without the ability, and one with it, alike but for that.
static FLAG: CardDef = CardDef { name: "Demand Test Flag", power: Some(2), subtypes: SubtypeSet::of(&[Subtype::Flagbearer]), ..CREATURE };
static BEARER: CardDef = CardDef { name: "Demand Test Bearer", target_demands: &[FLAGBEARERS_FIRST], ..FLAG };
/// Another demand, of an artifact.
static CURATOR: CardDef = CardDef { name: "Demand Test Curator", target_demands: &[TargetDemand { among: an_artifact, words: "with at least one artifact" }], ..BEAR };

const SPELL: CardDef = CardDef { cost: mana("{0}"), has_cost: true, types: TypeSet::of(&[CardType::Sorcery]), ..CardDef::BLANK };
static ONE: CardDef = CardDef { name: "Demand Test One", spell: spell(&[target(creature)], nothing), ..SPELL };
static ONE_OR_NONE: CardDef = CardDef { name: "Demand Test One Or None", spell: spell(&[up_to(1, creature)], nothing), ..SPELL };
static NO_FLAG: CardDef = CardDef { name: "Demand Test No Flag", spell: spell(&[target(artifact)], nothing), ..SPELL };
static TWO: CardDef = CardDef { name: "Demand Test Two", spell: spell(&[target(either).between(2, 2)], nothing), ..SPELL };
static UP_TO_TWO: CardDef = CardDef { name: "Demand Test Up To Two", spell: spell(&[up_to(2, either)], nothing), ..SPELL };
static ANY_NUMBER: CardDef = CardDef { name: "Demand Test Any Number", spell: spell(&[up_to(TargetSpec::ANY_NUMBER, creature)], nothing), ..SPELL };
static ANY_TWO: CardDef = CardDef { name: "Demand Test Any Two", spell: spell(&[ANY.between(1, 2)], nothing), ..SPELL };
static UNLIKE: CardDef = CardDef { name: "Demand Test Unlike", spell: spell(&[target(creature).between(2, 2).together(DIFFERENT_POWERS)], nothing), ..SPELL };
static ANOTHER: CardDef = CardDef { name: "Demand Test Another", spell: spell(&[target(creature), target(another_creature)], nothing), ..SPELL };
static THREE: CardDef = CardDef { name: "Demand Test Three", spell: spell(&[target(creature), target(another_creature), target(another_creature)], nothing), ..SPELL };
static THREE_OF_YOURS: CardDef =
    CardDef { name: "Demand Test Three Of Yours", spell: spell(&[target(your_creature), target(another_of_yours), target(another_of_yours)], nothing), ..SPELL };
static TWO_ANY_NUMBERS: CardDef =
    CardDef { name: "Demand Test Two Any Numbers", spell: spell(&[up_to(TargetSpec::ANY_NUMBER, creature), up_to(TargetSpec::ANY_NUMBER, another_of_yours)], nothing), ..SPELL };
static ONE_EACH: CardDef = CardDef { name: "Demand Test One Each", spell: spell(&[up_to(1, artifact), up_to(1, creature)], nothing), ..SPELL };
static LINKED: CardDef = CardDef { name: "Demand Test Linked", spell: spell(&[target(creature), target(same_controllers_creature)], nothing), ..SPELL };
static YOURS_FIRST: CardDef = CardDef { name: "Demand Test Yours First", spell: spell(&[target(your_creature), up_to(2, either), target(ANY.filter)], nothing), ..SPELL };
static EACH: CardDef = CardDef { name: "Demand Test Each", spell: spell(&[target(the_slots_opponents).between(0, TargetSpec::EACH_OPPONENT), target(artifact)], nothing), ..SPELL };
static SPLIT: CardDef = CardDef { name: "Demand Test Split", spell: spell(&[ANY.between(1, 2)], nothing), divide: Some(Divide { total: 3, reads: None }), ..SPELL };
static SPLIT_MORE: CardDef =
    CardDef { name: "Demand Test Split More", spell: spell(&[up_to(TargetSpec::ANY_NUMBER, creature), target(either)], nothing), divide: Some(Divide { total: 2, reads: None }), ..SPELL };
static MODES: ModalDef = modes(&[
    mode(nothing, "An artifact.").targets(&[target(artifact)]),
    mode(nothing, "A creature.").targets(&[target(creature)]),
    mode(nothing, "Up to one of either.").targets(&[up_to(1, either)]),
])
.choose(1, 2);
static CHOICE: CardDef = CardDef { name: "Demand Test Choice", spell: Some(SpellDef::MODAL), modal: Some(&MODES), ..SPELL };
/// An Arcane spell, and a card spliced onto it.
static ARCANE: CardDef = CardDef { name: "Demand Test Arcane", spell: spell(&[target(either)], nothing), subtypes: SubtypeSet::of(&[Subtype::Arcane]), ..SPELL };
static HUNT: CardDef = CardDef { name: "Demand Test Hunt", spell: spell(&[target(creature)], nothing), splice: Some(Splice::onto_arcane(cost("{0}"))), ..SPELL };
/// Activated abilities of an artifact: one target, and two slots.
static WAND: CardDef = CardDef { name: "Demand Test Wand", abilities: &[ability(Cost::NONE, nothing, "{0}: Target creature.").targets(&[target(creature)])], ..STONE };
static STAFF: CardDef =
    CardDef { name: "Demand Test Staff", abilities: &[ability(Cost::NONE, nothing, "{0}: Target artifact or creature, and another creature.").targets(&[target(either), target(another_creature)])], ..STONE };
static ENTERING: CardDef = CardDef {
    name: "Demand Test Entering",
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[triggered(cantrip_mechanics::triggers::THIS_ENTERS, nothing, "When this enters, target creature.").targets(&[target(creature)])],
    ..SPELL
};
static SHROUD: CardDef = CardDef { name: "Demand Test Shroud", keywords: Keywords::of(&[Keyword::Shroud]), ..BEARER };
static SHROUDED_FLAG: CardDef = CardDef { name: "Demand Test Shrouded Flag", keywords: Keywords::of(&[Keyword::Shroud]), ..FLAG };

static CARDS: [&CardDef; 33] = [
    &FILLER, &BEAR, &OGRE, &STONE, &FLAG, &BEARER, &CURATOR, &ONE, &ONE_OR_NONE, &NO_FLAG, &TWO, &UP_TO_TWO, &ANY_NUMBER, &ANY_TWO, &UNLIKE, &ANOTHER, &ONE_EACH, &LINKED, &YOURS_FIRST, &EACH,
    &SPLIT, &SPLIT_MORE, &CHOICE, &ARCANE, &HUNT, &WAND, &STAFF, &ENTERING, &SHROUD, &SHROUDED_FLAG, &THREE, &THREE_OF_YOURS, &TWO_ANY_NUMBERS,
];

/// Your main phase of a game of `players` with `board` on the battlefield and `hand` in your hand, in that order.
fn game(players: usize, board: &[(&'static CardDef, PlayerId)], hand: &[&'static CardDef]) -> (Game, Vec<ObjectId>, Vec<ObjectId>) {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new(CARDS)));
    let mut g = Game::new(table, &Setup { decks: vec![vec![table.id_of(&FILLER); 20]; players], ..Default::default() });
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
    let board = board.iter().map(|&(def, owner)| put(def, owner, Zone::BATTLEFIELD)).collect();
    let hand = hand.iter().map(|&def| put(def, YOU, Zone::hand(YOU))).collect();
    (g, board, hand)
}

fn next(g: &mut Game) -> Request {
    g.run();
    g.pending().cloned().expect("a question")
}

/// An announcement: its modes and spliced cards, and the targets of each of its specs.
type Announced = ((u32, Vec<ObjectId>), BTreeMap<u8, Vec<Target>>);

fn subsets<T: Clone>(all: &[T], least: usize, most: usize) -> Vec<Vec<T>> {
    (0..1usize << all.len()).map(|set| all.iter().enumerate().filter(|(i, _)| set & (1 << i) != 0).map(|(_, t)| t.clone()).collect::<Vec<T>>()).filter(|s| (least..=most).contains(&s.len())).collect()
}

/// Every announcement of `source` there is, by answering each question of it in every way the core takes; each way of answering one
/// leads to at least one. What a client is told of a choice of targets as it is made is checked on the way.
fn announcements(g: &mut Game, source: ObjectId) -> HashSet<Announced> {
    let r = next(g);
    let RequestKind::Priority { options } = &r.kind else { panic!("priority, not {:?}", r.kind) };
    let mut found = HashSet::new();
    for o in options.iter().filter(|o| o.source == Some(source)) {
        let mut actions: Vec<Vec<Target>> = o.target_candidates.iter().map(|&t| vec![t]).collect();
        if o.target_candidates.is_empty() || o.targets_optional {
            actions.push(Vec::new());
        }
        for targets in actions {
            walk(g, &r, Answer::Act(Action { targets, ..Action::of(o) }), &mut found);
        }
    }
    found
}

fn walk(g: &mut Game, r: &Request, answer: Answer, found: &mut HashSet<Announced>) {
    let (at, had) = (g.at, found.len());
    g.answer(r.id, r.player, answer.clone()).unwrap_or_else(|e| panic!("{answer:?} to {:?}: {e:?}", r.kind));
    let mut some = false;
    let r = next(g);
    let mut answers = Vec::new();
    match &r.kind {
        RequestKind::ChooseTarget { candidates, least, count, .. } => {
            let legal: Vec<Vec<Target>> = subsets(candidates, *least as usize, *count as usize).into_iter().filter(|t| check(g, &r, &Answer::Targets(t.clone())).is_ok()).collect();
            judged(g, &r, candidates, &legal);
            answers.extend(legal.into_iter().map(Answer::Targets));
        }
        RequestKind::ChooseDividedTargets { candidates, total, .. } => {
            let shares = |t: Vec<Target>| Answer::Divided(t.iter().enumerate().map(|(i, &t2)| (t2, if i == 0 { total + 1 - t.len() as u32 } else { 1 })).collect());
            let legal: Vec<Vec<Target>> = subsets(candidates, 0, *total as usize).into_iter().filter(|t| check(g, &r, &shares(t.clone())).is_ok()).collect();
            judged(g, &r, candidates, &legal);
            answers.extend(legal.into_iter().map(shares));
        }
        RequestKind::ChooseModes { eligible, .. } => answers.extend(subsets(eligible, 0, 3).into_iter().map(Answer::Modes)),
        RequestKind::ChooseCards { cards, .. } => answers.extend(subsets(cards, 0, 3).into_iter().map(Answer::Cards)),
        RequestKind::PayCosts { options, .. } => {
            answers.extend(options.iter().filter(|o| o.kind == ActionKind::ConfirmCasting).map(|o| Answer::Act(Action::of(o))));
        }
        RequestKind::Priority { .. } => {
            let Some(&item) = g.state.stack.last() else {
                // Taken back, with no target left for its last slot: only where the first slot's choice can leave none.
                let hand = g.state.zone(Zone::hand(YOU));
                assert!(hand.iter().any(|&id| g.card_table().get(g.state.obj(id).card).name == LINKED.name), "{answer:?} was taken back");
                g.goto(at);
                return;
            };
            let mut slots: BTreeMap<u8, Vec<Target>> = BTreeMap::new();
            for (&t, &spec) in g.state.targets(&item).iter().zip(g.state.spec_of(&item)) {
                if t != Target::None {
                    slots.entry(spec).or_default().push(t);
                }
            }
            let spliced = g.state.members(item.members)[..item.data[0] as usize].to_vec();
            found.insert(((item.modes, if item.kind == StackKind::Spell { spliced } else { Vec::new() }), slots));
            some = true;
        }
        other => panic!("unexpected {other:?}"),
    }
    answers.retain(|a| check(g, &r, a).is_ok());
    for answer in answers {
        walk(g, &r, answer, found);
        some = true;
    }
    assert!(some && found.len() >= had, "{answer:?} leads nowhere: {:?}", r.kind);
    g.goto(at);
}

/// The verdicts a client is given, against `legal`, the answers there are.
fn judged(g: &Game, r: &Request, candidates: &[Target], legal: &[Vec<Target>]) {
    assert!(!legal.is_empty(), "no answer to {:?}", r.kind);
    if target_verdict(g, r, &[]).is_none() {
        // Every candidate of a slot that judges them not is part of an answer.
        assert!(candidates.iter().all(|t| legal.iter().any(|l| l.contains(t))), "{:?}", r.kind);
        return;
    }
    assert!(first_obliged_answer(g, r).is_none_or(|a| check(g, r, &a).is_ok()));
    for picked in subsets(candidates, 0, candidates.len()) {
        let verdict = target_verdict(g, r, &picked).expect("judged");
        assert_eq!(verdict.complete, legal.contains(&picked), "{picked:?} of {:?}", r.kind);
        // What may be added reaches an answer with it, and nothing else does.
        for (i, t) in candidates.iter().enumerate().filter(|(_, t)| !picked.contains(t)) {
            let reaches = legal.iter().any(|l| l.contains(t) && picked.iter().all(|p| l.contains(p)));
            assert_eq!(verdict.addable.get(i), reaches, "{t:?} beside {picked:?} of {:?}", r.kind);
        }
    }
}

/// Checks `source`'s announcements in a position against the rule: `board` and `hand` as `game` has them, with the abilities of the
/// Flagbearers and of the curators, and `without` them. The number of announcements that the demands forbid.
fn against_the_rule(players: usize, board: &[(&'static CardDef, PlayerId)], hand: &[&'static CardDef]) -> usize {
    let plain: Vec<_> = board
        .iter()
        .map(|&(def, owner)| {
            let is = |other: &CardDef| def.name == other.name;
            (if is(&BEARER) { &FLAG } else if is(&SHROUD) { &SHROUDED_FLAG } else if is(&CURATOR) { &BEAR } else { def }, owner)
        })
        .collect();
    let (mut g, permanents, cards) = game(players, &plain, hand);
    let source = *cards.first().or(permanents.last()).expect("a spell, or the last permanent's ability");
    let free = announcements(&mut g, source);
    let (mut g, ids, _) = game(players, board, hand);
    let held = announcements(&mut g, source);
    // How many demands an announcement obeys: those of opponents' permanents.
    let demanders: Vec<Vec<Target>> = board
        .iter()
        .filter(|&&(def, owner)| owner != YOU && !def.target_demands.is_empty())
        .map(|&(def, _)| {
            let flags = def.name != CURATOR.name;
            let is = |d: &CardDef| if flags { d.subtypes.has(Subtype::Flagbearer) } else { d.types.has(CardType::Artifact) };
            board.iter().zip(&ids).filter(|((d, _), _)| is(d)).map(|(_, &id)| Target::Object(id)).collect()
        })
        .collect();
    let obeyed = |a: &Announced| demanders.iter().filter(|among| a.1.values().flatten().any(|t| among.contains(t))).count();
    // Where each opponent has a slot of their own ("for each opponent, up to one target ..."), each is announced a number.
    let theirs = |t: &Target| board.iter().zip(&ids).find(|(_, id)| Target::Object(**id) == *t).map(|((_, owner), _)| owner.0);
    let each = |spec: u8| spec == 0 && hand.first().is_some_and(|c| c.name == EACH.name);
    let numbers = |a: &Announced| {
        let of = |(&spec, t): (&u8, &Vec<Target>)| (spec, t.len(), if each(spec) { t.iter().map(theirs).collect() } else { Vec::new() });
        (a.0.clone(), a.1.iter().map(of).collect::<Vec<_>>())
    };
    let expected: HashSet<Announced> = free.iter().filter(|a| !free.iter().any(|b| numbers(a) == numbers(b) && obeyed(b) > obeyed(a))).cloned().collect();
    assert_eq!(held, expected, "{} with {:?}", hand.first().map_or("the ability", |c| c.name), board.iter().map(|(d, p)| (d.name, p.0)).collect::<Vec<_>>());
    free.len() - expected.len()
}

static SPELLS: [&CardDef; 16] = [
    &ONE, &ONE_OR_NONE, &NO_FLAG, &TWO, &UP_TO_TWO, &ANY_NUMBER, &ANY_TWO, &UNLIKE, &ANOTHER, &ONE_EACH, &LINKED, &YOURS_FIRST, &EACH, &SPLIT, &SPLIT_MORE, &CHOICE,
];

#[test]
fn every_announcement_an_opponents_flagbearer_leaves_is_the_rules() {
    let board = [(&BEAR, YOU), (&STONE, YOU), (&BEARER, THEM), (&OGRE, THEM)];
    for spell in SPELLS {
        let forbidden = against_the_rule(2, &board, &[spell]);
        // No artifact is a Flagbearer, and the only two creatures of one player have the Flagbearer among them.
        assert_eq!(forbidden > 0, spell.name != NO_FLAG.name && spell.name != LINKED.name, "{}", spell.name);
    }
    // With two of your own, the first of them can be no first target.
    assert_eq!(against_the_rule(2, &[(&BEAR, YOU), (&BEAR, YOU), (&BEARER, THEM), (&OGRE, THEM)], &[&LINKED]), 2);
}

#[test]
fn any_players_flagbearer_will_do() {
    let board = [(&FLAG, YOU), (&BEAR, YOU), (&STONE, THEM), (&BEARER, THEM)];
    for spell in SPELLS {
        against_the_rule(2, &board, &[spell]);
    }
}

#[test]
fn as_many_demands_as_can_be_are_obeyed_together() {
    // Two that demand an artifact against one that demands a Flagbearer, where one target can't be both.
    let board = [(&STONE, YOU), (&BEARER, THEM), (&CURATOR, THEM), (&CURATOR, THEM)];
    for spell in SPELLS {
        against_the_rule(2, &board, &[spell]);
    }
    let (mut g, ids, cards) = game(2, &board, &[&ONE]);
    let held = announcements(&mut g, cards[0]);
    assert_eq!(held.iter().map(|a| a.1[&0].clone()).collect::<Vec<_>>(), [vec![Target::Object(ids[1])]], "no artifact is a creature");
}

#[test]
fn a_flagbearer_that_cant_be_a_target_or_that_is_your_own_demands_nothing() {
    for board in [[(&BEAR, YOU), (&STONE, YOU), (&SHROUD, THEM), (&OGRE, THEM)], [(&BEARER, YOU), (&STONE, YOU), (&BEAR, THEM), (&OGRE, THEM)]] {
        for spell in SPELLS {
            assert_eq!(against_the_rule(2, &board, &[spell]), 0, "{}", spell.name);
        }
    }
}

#[test]
fn each_opponents_slot_and_a_third_players_flagbearer() {
    let board = [(&STONE, YOU), (&STONE, THEM), (&BEARER, THIRD), (&BEAR, THIRD)];
    for spell in SPELLS {
        against_the_rule(3, &board, &[spell]);
    }
}

#[test]
fn a_spliced_cards_slot_may_be_the_one_that_obeys() {
    let board = [(&STONE, YOU), (&BEARER, THEM), (&OGRE, THEM)];
    assert!(against_the_rule(2, &board, &[&ARCANE, &HUNT]) > 0);
    assert!(against_the_rule(2, &board, &[&ARCANE, &HUNT, &HUNT]) > 0);
    // The first question of its targets waits for the splicing, and an artifact is among them while the other card's can obey.
    let (mut g, ids, cards) = game(2, &board, &[&ARCANE, &HUNT]);
    let held = announcements(&mut g, cards[0]);
    assert!(held.iter().any(|a| a.1[&0] == [Target::Object(ids[0])] && a.1.get(&1).is_some_and(|t| *t == [Target::Object(ids[1])])));
}

#[test]
fn activated_abilities_are_held_to_it() {
    let board = [(&BEAR, YOU), (&BEARER, THEM), (&OGRE, THEM), (&WAND, YOU)];
    assert_eq!(against_the_rule(2, &board, &[]), 2, "only the Flagbearer of three creatures");
    let board = [(&BEAR, YOU), (&BEARER, THEM), (&OGRE, THEM), (&STAFF, YOU)];
    assert!(against_the_rule(2, &board, &[]) > 0);
}

#[test]
fn a_triggered_ability_is_not() {
    let (mut g, _, cards) = game(2, &[(&BEAR, YOU), (&BEARER, THEM), (&OGRE, THEM)], &[&ENTERING]);
    let mut r = next(&mut g);
    let RequestKind::Priority { options } = &r.kind else { panic!("{:?}", r.kind) };
    let act = Answer::Act(Action::of(options.iter().find(|o| o.source == Some(cards[0])).expect("offered")));
    g.answer(r.id, r.player, act).unwrap();
    r = next(&mut g);
    while matches!(r.kind, RequestKind::Priority { .. }) && !g.state.stack.is_empty() {
        g.answer(r.id, r.player, Answer::Pass).unwrap();
        r = next(&mut g);
    }
    let RequestKind::ChooseTarget { candidates, obliged, .. } = &r.kind else { panic!("{:?}", r.kind) };
    assert!(candidates.len() == 3 && obliged.is_none());
}

/// The order of the targets is not the question's: a choice with a Flagbearer picked last is as good.
#[test]
fn a_refusal_says_what_is_demanded() {
    let (mut g, ids, cards) = game(2, &[(&BEAR, YOU), (&BEARER, THEM), (&OGRE, THEM)], &[&TWO]);
    let r = next(&mut g);
    let RequestKind::Priority { options } = &r.kind else { panic!("{:?}", r.kind) };
    let act = Answer::Act(Action::of(options.iter().find(|o| o.source == Some(cards[0])).expect("offered")));
    g.answer(r.id, r.player, act).unwrap();
    let r = next(&mut g);
    let chosen = |at: [usize; 2]| Answer::Targets(at.map(|i| Target::Object(ids[i])).to_vec());
    let refused = check(&g, &r, &chosen([0, 2])).unwrap_err();
    assert_eq!(refused.0, "targets that are not with at least one Flagbearer together (CR 601.2c)");
    assert!(check(&g, &r, &chosen([2, 1])).is_ok() && check(&g, &r, &chosen([1, 0])).is_ok());
}

/// Slots that read what was chosen before them, over a board of a hundred creatures: whether the demand can be obeyed, can't be by a
/// Flagbearer nothing can target, or can't be by one that is no target of a slot that asks what was chosen first, each question is
/// answered without looking at every announcement there is.
#[test]
fn a_crowded_board_is_not_searched_target_by_target() {
    for (bearer, spell, demanded) in [
        (&BEARER, &THREE, true),
        (&SHROUD, &THREE, false),
        (&BEARER, &THREE_OF_YOURS, false),
        (&SHROUD, &THREE_OF_YOURS, false),
        (&BEARER, &TWO_ANY_NUMBERS, true),
        (&SHROUD, &TWO_ANY_NUMBERS, false),
    ] {
        let mut board: Vec<(&'static CardDef, PlayerId)> = vec![(&BEAR, YOU); 60];
        board.extend(vec![(&OGRE, THEM); 40]);
        board.push((bearer, THEM));
        let (mut g, ids, cards) = game(2, &board, &[spell]);
        let flag = Target::Object(*ids.last().expect("the Flagbearer"));
        let mut r = next(&mut g);
        let RequestKind::Priority { options } = &r.kind else { panic!("{:?}", r.kind) };
        let mut answer = Answer::Act(Action::of(options.iter().find(|o| o.source == Some(cards[0])).expect("offered")));
        let mut chosen: Vec<Target> = Vec::new();
        loop {
            g.answer(r.id, r.player, answer).unwrap();
            r = next(&mut g);
            let RequestKind::ChooseTarget { candidates, .. } = &r.kind else { break };
            // The first that isn't the Flagbearer, where one may be.
            let first = candidates.iter().copied().find(|&t| t != flag).unwrap_or(flag);
            let picked = if target_verdict(&g, &r, &[first]).is_none_or(|v| v.complete) { vec![first] } else { vec![first, flag] };
            if spell.name == TWO_ANY_NUMBERS.name && picked.len() == 2 {
                let four: Vec<Target> = candidates.iter().copied().filter(|&t| t != flag).take(4).collect();
                let verdict = target_verdict(&g, &r, &four).expect("judged");
                assert!(!verdict.complete && verdict.addable.ones().count() == candidates.len() - 4);
            }
            chosen.extend(&picked);
            answer = Answer::Targets(picked);
        }
        assert_eq!(chosen.contains(&flag), demanded, "{} with {}", spell.name, bearer.name);
    }
}
