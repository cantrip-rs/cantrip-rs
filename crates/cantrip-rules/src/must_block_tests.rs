//! "Target creature blocks this turn if able" (CR 509.1c, `EffectKind::MustBlock`), over test cards: one requirement, obeyed
//! by blocking any attacker the creature may block; none where the creature is tapped, can't block or may block nothing; with
//! menace, obeyed only with a second blocker and not required without one; and counted with Lure-style requirements in the
//! most a declaration must obey. Every declaration is judged by the core's validator (`BlockRequirements::judge`). Beside them, the
//! restriction "it can't be blocked this turn" (`EffectKind::CantBeBlocked`), which outlasts the attacker losing its abilities,
//! a resolved "can't be blocked this turn except by ..." (`EffectKind::BlockRestriction`), which does too, and a resolved
//! "can't block this creature this turn" (`EffectKind::CantBlockAttacker`), about one pair of creatures.

use crate::{Game, Setup};
use cantrip_api::*;

const P0: PlayerId = PlayerId(0);
const P1: PlayerId = PlayerId(1);

fn creature_target(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if q.chars(id).is(CardType::Creature))
}

/// Target creature blocks this turn if able.
fn provoke(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(id) = item.target(0) {
        g.add_effect(item.object, id, EffectKind::MustBlock, Duration::EndOfTurn);
    }
    Ok(())
}

/// All creatures able to block this creature do so.
fn lures(_: &dyn Query, source: ObjectId, _: ObjectId, attacker: ObjectId) -> bool {
    attacker == source
}

/// This creature must be blocked if able.
fn must_be_blocked(_: &dyn Query, source: ObjectId, attacker: ObjectId) -> bool {
    attacker == source
}

static CREATURE: [TargetSpec; 1] = [target(creature_target)];
static FILLER: CardDef = CardDef { name: "Must Block Test Filler", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };
static PROVOKE: CardDef =
    CardDef { name: "Must Block Test Provoke", types: TypeSet::of(&[CardType::Instant]), spell: spell(&CREATURE, provoke), ..CardDef::BLANK };
const fn creature(name: &'static str, keywords: Keywords) -> CardDef {
    CardDef { name, types: TypeSet::of(&[CardType::Creature]), power: Some(2), toughness: Some(2), keywords, ..CardDef::BLANK }
}
static BEAR: CardDef = creature("Must Block Test Bear", Keywords::NONE);
// Printed callers: Foriysian Brigade and Palace Guard; Brave the Sands and High Ground impose a separate rule.
static TWO_BLOCKS: CardDef = CardDef { abilities: &[block_allowance(1, "This creature can block an additional creature each combat.")], ..creature("Block Test Two", Keywords::NONE) };
fn dynamic_blocks(q: &dyn Query, asker: &Asker) -> u32 { u32::from(q.state().obj(asker.source).damage > 0) }
static DYNAMIC_BLOCKS: CardDef = CardDef { abilities: &[block_allowance_by(dynamic_blocks, "Can block an additional creature while damaged.")], ..creature("Dynamic Block Test", Keywords::NONE) };
static ANY_BLOCKS: CardDef = CardDef { abilities: &[block_allowance(u32::MAX, "This creature can block any number of creatures.")], ..creature("Block Test Any", Keywords::NONE) };
static GOBLIN_ATTACKER: CardDef = CardDef { subtypes: SubtypeSet::of(&[Subtype::Goblin]), ..creature("Block Test Goblin", Keywords::NONE) };
fn whenever_blocks(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event { Event::Blocks { blocker, declared: true, .. } if *blocker == source => Fired::PLAIN, _ => None }
}
fn blocks_goblin(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event { Event::Blocks { blocker, attacker, .. } if *blocker == source && q.chars(*attacker).has_subtype(Subtype::Goblin) => Fired::PLAIN, _ => None }
}
fn no_effect(_: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> { Ok(()) }
static BLOCK_WITNESS: CardDef = CardDef { abilities: &[
    block_allowance(1, "This creature can block an additional creature each combat."),
    triggered(when(EventMask::BLOCKS, whenever_blocks), no_effect, "Whenever this creature blocks."),
    triggered(when(EventMask::BLOCKS, blocks_goblin), no_effect, "Whenever this creature blocks a Goblin."),
], ..creature("Block Test Witness", Keywords::NONE) };

fn one_more_you_control(q: &dyn Query, source: ObjectId, blocker: ObjectId) -> u32 {
    u32::from(q.controller(source) == q.controller(blocker))
}
static SHARED_BLOCKS: CardDef = CardDef { name: "Block Test Shared", types: TypeSet::of(&[CardType::Enchantment]), additional_blocks: &[one_more_you_control], ..CardDef::BLANK };
static GRANT_BLOCKS: CardDef = CardDef { name: "Block Test Grant", delayed: &[block_allowance(1, "This creature can block an additional creature each combat.")], ..CardDef::BLANK };
fn affected_creatures(q: &dyn Query, _: &Asker, _: Target, id: ObjectId) -> bool { q.chars(id).is(CardType::Creature) }
static RULE_BLOCKS: CardDef = CardDef { name: "Block Test Rule", lasting_rules: &[LastingRule { text: "Creatures can block an additional creature this turn.", rule: LastingRuleKind::AdditionalBlocks(1), applies: affected_creatures }, LastingRule { text: "Creatures block this turn if able.", rule: LastingRuleKind::MustBlock, applies: affected_creatures }], ..CardDef::BLANK };

static MENACE: CardDef = creature("Must Block Test Menace", Keywords::of(&[Keyword::Menace]));
static FLYER: CardDef = creature("Must Block Test Flyer", Keywords::of(&[Keyword::Flying]));
static LONE: CardDef = creature("Must Block Test Lone", Keywords::of(&[Keyword::CantBeBlockedByMoreThanOne]));
static LURE: CardDef = CardDef { block_requirements: &[lures], ..creature("Must Block Test Lure", Keywords::NONE) };
static RULE_BAIT: CardDef = CardDef { name: "Must Block Test Rule Bait", lasting_rules: &[LastingRule { text: "Creatures must be blocked this turn if able.", rule: LastingRuleKind::MustBeBlocked, applies: affected_creatures }, LastingRule { text: "Creatures can't be blocked by more than one creature this turn.", rule: LastingRuleKind::CantBeBlockedByMoreThanOne, applies: affected_creatures }], ..CardDef::BLANK };
fn affected_others(q: &dyn Query, _: &Asker, about: Target, id: ObjectId) -> bool { about != Target::Object(id) && q.chars(id).is(CardType::Creature) }
static RULE_LURE: CardDef = CardDef { name: "Must Block Test Rule Lure", lasting_rules: &[LastingRule { text: "All creatures able to block target creature this turn do so.", rule: LastingRuleKind::MustBlockTheOneNamed, applies: affected_others }], ..CardDef::BLANK };
static BAIT: CardDef = CardDef { must_be_blocked: &[must_be_blocked], ..creature("Must Block Test Bait", Keywords::NONE) };
static MENACE_BAIT: CardDef = CardDef { must_be_blocked: &[must_be_blocked], ..creature("Must Block Test Menace Bait", Keywords::of(&[Keyword::Menace])) };
static UNBLOCKABLE: CardDef = creature("Must Block Test Unblockable", Keywords::of(&[Keyword::CantBeBlocked]));
static HASTY: CardDef = creature("Must Block Test Hasty", Keywords::of(&[Keyword::Haste]));
/// "This creature can't be blocked this turn except by creatures with haste": the creature it is on, as an attacker.
fn except_by_haste(q: &dyn Query, on: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    on != attacker || q.chars(blocker).has(Keyword::Haste)
}
static RESTRICTING: CardDef = CardDef {
    lasting_block_rules: &[LastingBlockRule { text: "Can't be blocked except by creatures with haste", allows: except_by_haste }],
    ..creature("Must Block Test Restricting", Keywords::NONE)
};

static ALL_BLOCK: CardDef = CardDef {
    name: "Must Block Test All Block",
    types: TypeSet::of(&[CardType::Enchantment]),
    blocks_each_combat: &[|_, _, _| true],
    ..CardDef::BLANK
};
static ATTACKER_CHOOSES: CardDef = CardDef {
    name: "Must Block Test Attacker Chooses",
    types: TypeSet::of(&[CardType::Enchantment]),
    attacking_player_chooses_blocks: true,
    ..CardDef::BLANK
};

fn table() -> &'static CardTable {
    Box::leak(Box::new(CardTable::new([&FILLER, &PROVOKE, &BEAR, &TWO_BLOCKS, &ANY_BLOCKS, &DYNAMIC_BLOCKS, &GOBLIN_ATTACKER, &BLOCK_WITNESS, &SHARED_BLOCKS, &GRANT_BLOCKS, &RULE_BLOCKS, &RULE_BAIT, &RULE_LURE, &MENACE, &FLYER, &LONE, &LURE, &BAIT, &MENACE_BAIT, &UNBLOCKABLE, &HASTY, &RESTRICTING, &ALL_BLOCK, &ATTACKER_CHOOSES])))
}

/// A game of two on turn 1, P0's deck starting with three Provokes, and `permanents` on the battlefield.
fn game(permanents: &[(&'static CardDef, PlayerId)]) -> (Game, Vec<ObjectId>) {
    let table = table();
    let filler = table.id_of(&FILLER);
    let deck = |provokes: usize| {
        let mut d: Vec<CardId> = vec![table.id_of(&PROVOKE); provokes];
        d.extend(std::iter::repeat_n(filler, 30));
        d
    };
    let mut g = Game::new(table, &Setup { decks: vec![deck(3), deck(0)], ..Default::default() });
    g.verify = true;
    let ids = permanents
        .iter()
        .map(|&(def, owner)| {
            let id = g.state.push_obj(Obj::new(table.id_of(def), owner, Zone::BATTLEFIELD));
            g.state.zone_push(Zone::BATTLEFIELD, id);
            id
        })
        .collect();
    (g, ids)
}

/// Runs the game, passing and declaring nothing, until `stop` says the question asked is the one wanted.
fn until(g: &mut Game, stop: impl Fn(&Game, &Request) -> bool) -> Request {
    for _ in 0..200 {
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

/// P0 casts Provoke at each of `provoked` in the first main phase, then attacks P1 with `attackers`: the declaration of
/// blockers P1 is asked for.
fn declare(g: &mut Game, provoked: &[ObjectId], attackers: &[ObjectId]) -> Request {
    attack(g, provoked, attackers).expect("P1 is asked for blockers")
}

/// `declare`, or none where P1 has no block to declare and is not asked.
fn attack(g: &mut Game, provoked: &[ObjectId], attackers: &[ObjectId]) -> Option<Request> {
    for &creature in provoked {
        let main = until(g, |g, r| r.player == P0 && g.state.turn.step() == Step::PrecombatMain && matches!(r.kind, RequestKind::Priority { .. }));
        let RequestKind::Priority { options } = &main.kind else { unreachable!() };
        let option = options
            .iter()
            .find(|o| o.kind == ActionKind::CastSpell && o.source.is_some_and(|s| g.state.obj(s).card == g.cards.id_of(&PROVOKE)))
            .expect("Provoke is offered");
        let mut action = Action::of(option);
        action.targets = vec![Target::Object(creature)];
        g.answer(main.id, P0, Answer::Act(action)).unwrap();
        until(g, |g, r| g.state.stack.is_empty() && r.player == P0 && matches!(r.kind, RequestKind::Priority { .. }));
    }
    let attack = until(g, |_, r| matches!(r.kind, RequestKind::DeclareAttackers { .. }));
    g.answer(attack.id, P0, Answer::Attack(attackers.iter().map(|&a| (a, Target::Player(P1))).collect())).unwrap();
    let next = until(g, |g, r| matches!(r.kind, RequestKind::DeclareBlockers { .. }) || g.state.turn.step() > Step::DeclareBlockers);
    matches!(next.kind, RequestKind::DeclareBlockers { .. }).then_some(next)
}

fn rules(request: &Request) -> &BlockRequirements {
    let RequestKind::DeclareBlockers { requirements, .. } = &request.kind else { panic!("not a declaration of blockers") };
    requirements
}

fn legal(g: &Game, request: &Request, blocks: &[(ObjectId, ObjectId)]) -> bool {
    crate::check_answer(g, request, &Answer::Block(blocks.to_vec())).is_ok()
}

/// A creature that blocks this turn if able is one requirement, obeyed by blocking either attacker; declaring no blockers, or
/// blocking with only the other creature, is refused. The block declared is made.
#[test]
fn a_creature_that_blocks_if_able_blocks_any_attacker() {
    let (mut g, ids) = game(&[(&BEAR, P0), (&BEAR, P0), (&BEAR, P1), (&BEAR, P1)]);
    let (a1, a2, x, y) = (ids[0], ids[1], ids[2], ids[3]);
    let ask = declare(&mut g, &[x], &[a1, a2]);
    assert_eq!(rules(&ask).required, vec![RequiredBlock { blocker: Some(x), attacker: None, exactly_one: false }]);
    assert_eq!(rules(&ask).most, 1);
    assert!(!legal(&g, &ask, &[]));
    assert!(!legal(&g, &ask, &[(y, a1)]));
    assert!(legal(&g, &ask, &[(x, a1)]) && legal(&g, &ask, &[(x, a2)]) && legal(&g, &ask, &[(x, a2), (y, a2)]));
    let verdict = rules(&ask).judge(allowed(&ask), &[], true);
    assert_eq!(verdict.issue.map(|i| (i.creature, i.rule)), Some((x, "509.1c")));
    g.answer(ask.id, P1, Answer::Block(vec![(x, a2)])).unwrap();
    g.run();
    assert_eq!(g.state.blocks.iter().map(|b| (b.blocker, b.attacker)).collect::<Vec<_>>(), vec![(x, a2)]);
}

/// "All creatures block each combat if able" (`CardDef::blocks_each_combat`, CR 509.1c): one requirement for each creature that may
/// block something, so one able to block two attackers obeys it by blocking either, and one that can reach none is required nothing.
#[test]
fn a_creature_that_blocks_each_combat_blocks_any_one_attacker() {
    let (mut g, ids) = game(&[(&FLYER, P0), (&FLYER, P0), (&ALL_BLOCK, P0), (&BEAR, P1)]);
    assert!(attack(&mut g, &[], &[ids[0], ids[1]]).is_none(), "nothing can block a flyer");
    let (mut g, ids) = game(&[(&BEAR, P0), (&BEAR, P0), (&ALL_BLOCK, P0), (&TWO_BLOCKS, P1), (&BEAR, P1)]);
    let (a, b, two, bear) = (ids[0], ids[1], ids[3], ids[4]);
    let ask = declare(&mut g, &[], &[a, b]);
    assert_eq!(rules(&ask).required.len(), 2);
    assert!(legal(&g, &ask, &[(two, a), (bear, a)]));
    assert!(legal(&g, &ask, &[(two, a), (two, b), (bear, b)]));
    assert!(!legal(&g, &ask, &[(two, a), (two, b)]));
    assert!(!legal(&g, &ask, &[]));
}

/// "The attacking player chooses how each creature blocks each combat" (`CardDef::attacking_player_chooses_blocks`, CR 509.1, 101.1),
/// whoever controls it: the active player is asked for the blocks; not once it has lost its abilities (CR 613.1f).
#[test]
fn the_attacking_player_declares_the_blocks_while_a_permanent_says_so() {
    for (loses, chooser) in [(false, P0), (true, P1)] {
        let (mut g, ids) = game(&[(&BEAR, P0), (&ATTACKER_CHOOSES, P1), (&BEAR, P1)]);
        if loses {
            let mut c = crate::Cx { g: &mut g, frame: 0, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
            cantrip_api::Game::add_effect(&mut c, ids[0], ids[1], EffectKind::LoseAllAbilities, Duration::Indefinite);
        }
        let ask = declare(&mut g, &[], &[ids[0]]);
        assert_eq!(ask.player, chooser);
        assert!(legal(&g, &ask, &[(ids[2], ids[0])]) && legal(&g, &ask, &[]));
    }
}

fn allowed(request: &Request) -> &[(ObjectId, ObjectId)] {
    let RequestKind::DeclareBlockers { allowed, .. } = &request.kind else { panic!("not a declaration of blockers") };
    allowed
}

/// "Blocks this creature this combat if able" (CR 509.1c, 702.39a): one requirement naming the blocker and that attacker.
/// Declaring no blocks, or blocking the other attacker, is refused; blocking the named attacker, with or without a second
/// blocker, is not. With the blocker tapped, or the named attacker out of reach, nothing is required of it.
#[test]
fn a_creature_that_must_block_one_attacker_blocks_that_one() {
    for case in ["untapped", "tapped", "flyer"] {
        let named: &'static CardDef = if case == "flyer" { &FLYER } else { &BEAR };
        let (mut g, ids) = game(&[(named, P0), (&BEAR, P0), (&BEAR, P1), (&BEAR, P1)]);
        let (a1, a2, x, y) = (ids[0], ids[1], ids[2], ids[3]);
        if case == "tapped" {
            g.state.update_obj(x, |o| o.tapped = true);
        }
        let timestamp = g.state.timestamp();
        g.state.effect_push(ContinuousEffect { source: a1, controller: P0, timestamp, affected: x, kind: EffectKind::MustBlockAttacker(a1), duration: Duration::EndOfCombat, words: Words::NONE });
        let ask = declare(&mut g, &[], &[a1, a2]);
        if case == "untapped" {
            assert_eq!(rules(&ask).required, vec![RequiredBlock { blocker: Some(x), attacker: Some(a1), exactly_one: false }]);
            assert!(!legal(&g, &ask, &[]) && !legal(&g, &ask, &[(x, a2)]) && !legal(&g, &ask, &[(y, a1)]));
            assert!(legal(&g, &ask, &[(x, a1)]) && legal(&g, &ask, &[(x, a1), (y, a2)]) && legal(&g, &ask, &[(x, a1), (y, a1)]));
        } else {
            assert!(rules(&ask).required.is_empty(), "{case}: the creature is required to block");
            assert!(legal(&g, &ask, &[]), "{case}: declaring no blockers is refused");
        }
    }
}

/// The requirement is not obeyed where the restrictions keep the creature from blocking (CR 509.1c, the rulings): tapped, by
/// an effect that says it can't block, or with no attacker it may block (a flyer, for a creature without flying or reach).
#[test]
fn a_creature_unable_to_block_is_required_nothing() {
    for case in ["tapped", "can't block", "flyer"] {
        let attacker: &'static CardDef = if case == "flyer" { &FLYER } else { &BEAR };
        let (mut g, ids) = game(&[(attacker, P0), (&BEAR, P1), (&BEAR, P1)]);
        let (a, x) = (ids[0], ids[1]);
        match case {
            "tapped" => g.state.update_obj(x, |o| o.tapped = true),
            "can't block" => {
                let timestamp = g.state.timestamp();
                g.state.effect_push(ContinuousEffect { source: x, controller: P0, timestamp, affected: x, kind: EffectKind::CantBlock, duration: Duration::EndOfTurn, words: Words::NONE });
            }
            _ => {}
        }
        // The requirement is weighed as blockers are declared, whatever the creature was when Provoke resolved. With no
        // block possible P1 is not asked at all; otherwise nothing is required of the creature.
        if let Some(ask) = attack(&mut g, &[x], &[a]) {
            assert_eq!(rules(&ask).most, 0, "{case}: something is required");
            assert!(legal(&g, &ask, &[]), "{case}: declaring no blockers is refused");
            assert!(rules(&ask).required.is_empty(), "{case}: the creature is required to block");
        } else {
            assert_ne!(case, "can't block", "the other Bear could block");
        }
        assert!(g.state.blocks.is_empty() || case == "can't block");
    }
}

/// With menace, the provoked creature obeys only alongside a second blocker: with one able to join it, both block or the
/// declaration is refused; the creature alone may not block, and with no second creature nothing is required.
#[test]
fn a_menace_attacker_needs_a_second_blocker_for_the_requirement() {
    let (mut g, ids) = game(&[(&MENACE, P0), (&BEAR, P1), (&BEAR, P1)]);
    let (m, x, y) = (ids[0], ids[1], ids[2]);
    let ask = declare(&mut g, &[x], &[m]);
    assert_eq!(rules(&ask).most, 1);
    assert!(!legal(&g, &ask, &[]) && !legal(&g, &ask, &[(x, m)]));
    assert!(legal(&g, &ask, &[(x, m), (y, m)]));
    let one = rules(&ask).judge(allowed(&ask), &[(x, m)], true);
    assert_eq!(one.addable, vec![(y, m)], "the second blocker is the one block that completes it");

    // With no second creature the menace attacker can't be blocked at all, so P1 is not asked, and no block is made.
    let (mut g, ids) = game(&[(&MENACE, P0), (&BEAR, P1)]);
    let (m, x) = (ids[0], ids[1]);
    assert!(attack(&mut g, &[x], &[m]).is_none());
    assert!(g.state.blocks.is_empty());
}

/// A Lure-style attacker and a provoked creature: X must block (any attacker), and X and Y must each block the lured
/// creature. X and Y both on it obey all three; X on the other attacker obeys one of X's, and is refused.
#[test]
fn a_requirement_to_block_counts_with_lure_requirements() {
    let (mut g, ids) = game(&[(&LURE, P0), (&BEAR, P0), (&BEAR, P1), (&BEAR, P1)]);
    let (l, a, x, y) = (ids[0], ids[1], ids[2], ids[3]);
    let ask = declare(&mut g, &[x], &[l, a]);
    assert_eq!(rules(&ask).required.len(), 3);
    assert_eq!(rules(&ask).most, 3);
    assert!(legal(&g, &ask, &[(x, l), (y, l)]));
    assert!(!legal(&g, &ask, &[(x, a), (y, l)]));
    assert!(!legal(&g, &ask, &[(y, l)]));
}

/// Two provoked creatures and two attackers: each creature is a requirement of its own, obeyed only where both block.
#[test]
fn each_provoked_creature_is_its_own_requirement() {
    let (mut g, ids) = game(&[(&BEAR, P0), (&BEAR, P0), (&BEAR, P1), (&BEAR, P1)]);
    let (a1, a2, x, y) = (ids[0], ids[1], ids[2], ids[3]);
    let ask = declare(&mut g, &[x, y], &[a1, a2]);
    assert_eq!(rules(&ask).most, 2);
    assert!(!legal(&g, &ask, &[(x, a1)]));
    assert!(legal(&g, &ask, &[(x, a1), (y, a1)]) && legal(&g, &ask, &[(x, a1), (y, a2)]));
}

/// CR 509.1c counts requirements, one per effect: X provoked twice and Y once, attacked by a creature only one creature may
/// block. X blocking obeys two, Y one: only X's block is legal.
#[test]
fn two_effects_on_one_creature_are_two_requirements() {
    let (mut g, ids) = game(&[(&LONE, P0), (&BEAR, P1), (&BEAR, P1)]);
    let (a, x, y) = (ids[0], ids[1], ids[2]);
    let ask = declare(&mut g, &[x, x, y], &[a]);
    assert_eq!(rules(&ask).required.len(), 3);
    assert_eq!(rules(&ask).most, 2);
    assert!(legal(&g, &ask, &[(x, a)]));
    assert!(!legal(&g, &ask, &[(y, a)]));
}

/// A resolved "it can't be blocked this turn" (`EffectKind::CantBeBlocked`) is an effect on the creature, not an ability it
/// gains (CR 113.1a, 611.2c), so a later "loses all abilities" (CR 613.1f: Turn to Frog) leaves it: no block of that attacker
/// is offered. The printed "can't be blocked" (`Keyword::CantBeBlocked`) is an ability, and the same loss takes it.
#[test]
fn a_resolved_cant_be_blocked_outlasts_losing_all_abilities_and_a_printed_one_does_not() {
    let (mut g, ids) = game(&[(&BEAR, P0), (&UNBLOCKABLE, P0), (&BEAR, P1)]);
    let (effect, printed, x) = (ids[0], ids[1], ids[2]);
    let push = |g: &mut Game, affected: ObjectId, kind: EffectKind| {
        let timestamp = g.state.timestamp();
        g.state.effect_push(ContinuousEffect { source: affected, controller: P0, timestamp, affected, kind, duration: Duration::EndOfTurn, words: Words::NONE });
    };
    push(&mut g, effect, EffectKind::CantBeBlocked);
    push(&mut g, effect, EffectKind::LoseAllAbilities);
    push(&mut g, printed, EffectKind::LoseAllAbilities);
    let ask = declare(&mut g, &[], &[effect, printed]);
    assert_eq!(allowed(&ask), &[(x, printed)]);
    assert!(!legal(&g, &ask, &[(x, effect)]));
}

/// A resolved "it can't be blocked this turn except by creatures with haste" (`EffectKind::BlockRestriction`, Gingerbrute's)
/// is an effect, not an ability (CR 113.1a, 611.2c): after the creature loses all abilities (CR 613.1f) only the hasty
/// creature is offered to block it, while a creature it is not on may still be blocked by either.
#[test]
fn a_resolved_block_restriction_outlasts_losing_all_abilities_and_is_only_on_its_creature() {
    let (mut g, ids) = game(&[(&RESTRICTING, P0), (&BEAR, P0), (&BEAR, P1), (&HASTY, P1)]);
    let (restricted, other, x, y) = (ids[0], ids[1], ids[2], ids[3]);
    let card = g.cards.id_of(&RESTRICTING);
    let push = |g: &mut Game, affected: ObjectId, kind: EffectKind| {
        let timestamp = g.state.timestamp();
        g.state.effect_push(ContinuousEffect { source: affected, controller: P0, timestamp, affected, kind, duration: Duration::EndOfTurn, words: Words::NONE });
    };
    push(&mut g, restricted, EffectKind::BlockRestriction { card, index: 0 });
    push(&mut g, restricted, EffectKind::LoseAllAbilities);
    let ask = declare(&mut g, &[], &[restricted, other]);
    let mut pairs = allowed(&ask).to_vec();
    pairs.sort();
    let mut expected = vec![(x, other), (y, restricted), (y, other)];
    expected.sort();
    assert_eq!(pairs, expected);
    assert!(!legal(&g, &ask, &[(x, restricted)]));
    assert!(legal(&g, &ask, &[(y, restricted)]));
}

/// "This creature must be blocked if able" (CR 509.1c): one requirement on the attacker, obeyed once by any creature blocking
/// it, however many do; declaring no block, or blocking only the other attacker, is refused, and blocking it twice is legal.
#[test]
fn an_attacker_that_must_be_blocked_is_blocked_by_any_creature() {
    let (mut g, ids) = game(&[(&BAIT, P0), (&BEAR, P0), (&BEAR, P1), (&BEAR, P1)]);
    let (bait, other, x, y) = (ids[0], ids[1], ids[2], ids[3]);
    let ask = declare(&mut g, &[], &[bait, other]);
    assert_eq!(rules(&ask).required, vec![RequiredBlock { blocker: None, attacker: Some(bait), exactly_one: false }]);
    assert_eq!(rules(&ask).most, 1);
    assert!(!legal(&g, &ask, &[]));
    assert!(!legal(&g, &ask, &[(x, other), (y, other)]));
    assert!(legal(&g, &ask, &[(x, bait)]) && legal(&g, &ask, &[(y, bait), (x, other)]) && legal(&g, &ask, &[(x, bait), (y, bait)]));
    let verdict = rules(&ask).judge(allowed(&ask), &[], true);
    assert_eq!(verdict.issue.map(|i| (i.creature, i.rule)), Some((bait, "509.1c")));
}

/// The requirement is only "if able": an attacker no creature may block (a flyer against creatures without flying or reach)
/// makes none, and the defender may declare no block.
#[test]
fn an_attacker_no_creature_may_block_is_required_nothing() {
    let (mut g, ids) = game(&[(&BAIT, P0), (&BEAR, P1)]);
    let (bait, x) = (ids[0], ids[1]);
    g.state.update_obj(x, |o| o.tapped = true);
    assert!(attack(&mut g, &[], &[bait]).is_none());
}

/// With menace the requirement is obeyed only by two blockers (CR 509.1c, 702.110b): one blocker is refused, two are legal, and
/// with a single creature able to block, the attacker can't be blocked at all and nothing is required.
#[test]
fn an_attacker_with_menace_that_must_be_blocked_needs_two_blockers_or_none_required() {
    let (mut g, ids) = game(&[(&MENACE_BAIT, P0), (&BEAR, P1), (&BEAR, P1)]);
    let (bait, x, y) = (ids[0], ids[1], ids[2]);
    let ask = declare(&mut g, &[], &[bait]);
    assert!(!legal(&g, &ask, &[]) && !legal(&g, &ask, &[(x, bait)]));
    assert!(legal(&g, &ask, &[(x, bait), (y, bait)]));

    let (mut g, ids) = game(&[(&MENACE_BAIT, P0), (&BEAR, P1)]);
    assert!(attack(&mut g, &[], &[ids[0]]).is_none());
}

/// Two attackers that must be blocked and one creature to block: the most that can be obeyed is one (the maximum rule, CR
/// 509.1c), so declaring no block is refused and blocking either attacker is legal.
#[test]
fn two_attackers_that_must_be_blocked_with_one_blocker_obey_the_most_possible() {
    let (mut g, ids) = game(&[(&BAIT, P0), (&BAIT, P0), (&BEAR, P1)]);
    let (a, b, x) = (ids[0], ids[1], ids[2]);
    let ask = declare(&mut g, &[], &[a, b]);
    assert_eq!(rules(&ask).required.len(), 2);
    assert_eq!(rules(&ask).most, 1);
    assert!(!legal(&g, &ask, &[]));
    assert!(legal(&g, &ask, &[(x, a)]) && legal(&g, &ask, &[(x, b)]));
}

/// A resolved "creatures must be blocked this turn if able" (CR 509.1c, 611.2c, `LastingRuleKind::MustBeBlocked`): one requirement
/// for each attacker it takes in, obeyed by any creature blocking that attacker; declaring no block is refused. Two such effects
/// make two requirements on each attacker, and an attacker no creature may block is required nothing.
#[test]
fn a_resolved_rule_that_creatures_must_be_blocked_is_one_requirement_on_each_attacker() {
    for effects in [1usize, 2] {
        let (mut g, ids) = game(&[(&BEAR, P0), (&BEAR, P0), (&BEAR, P1), (&BEAR, P1)]);
        let (a, b, x, y) = (ids[0], ids[1], ids[2], ids[3]);
        let card = g.cards.id_of(&RULE_BAIT);
        for _ in 0..effects { put_block_effect(&mut g, a, a, EffectKind::LastingRule { card, index: 0, about: Target::None, value: 0 }); }
        let ask = declare(&mut g, &[], &[a, b]);
        assert_eq!(rules(&ask).required.len(), 2 * effects);
        assert!(!legal(&g, &ask, &[]));
        assert!(!legal(&g, &ask, &[(x, a)]) && !legal(&g, &ask, &[(x, b), (y, b)]));
        assert!(legal(&g, &ask, &[(x, a), (y, b)]));
    }
    let (mut g, ids) = game(&[(&FLYER, P0), (&BEAR, P1)]);
    let card = g.cards.id_of(&RULE_BAIT);
    put_block_effect(&mut g, ids[0], ids[0], EffectKind::LastingRule { card, index: 0, about: Target::None, value: 0 });
    assert!(attack(&mut g, &[], &[ids[0]]).is_none());
}

/// A resolved "can't be blocked by more than one creature this turn" (CR 509.1b, `LastingRuleKind::CantBeBlockedByMoreThanOne`): each
/// attacker it takes in may have one blocker and not two, two such effects allow no fewer, the limit stays when the attacker loses its
/// abilities, it leaves one legal block where the attacker must be blocked as well, and with menace nothing can block.
#[test]
fn a_resolved_rule_that_creatures_cant_be_blocked_by_more_than_one_allows_one_blocker() {
    let limit = |g: &mut Game, id| {
        let card = g.cards.id_of(&RULE_BAIT);
        put_block_effect(g, id, id, EffectKind::LastingRule { card, index: 1, about: Target::None, value: 0 });
    };
    let (mut g, ids) = game(&[(&BEAR, P0), (&BEAR, P1), (&BEAR, P1)]);
    let (a, x, y) = (ids[0], ids[1], ids[2]);
    let ask = declare(&mut g, &[], &[a]);
    assert!(legal(&g, &ask, &[(x, a), (y, a)]));

    for (effects, lost) in [(1usize, false), (2, false), (1, true)] {
        let (mut g, ids) = game(&[(&BEAR, P0), (&BEAR, P0), (&BEAR, P1), (&BEAR, P1)]);
        let (a, b, x, y) = (ids[0], ids[1], ids[2], ids[3]);
        for _ in 0..effects { limit(&mut g, a); }
        if lost { put_block_effect(&mut g, a, a, EffectKind::LoseAllAbilities); }
        let ask = declare(&mut g, &[], &[a, b]);
        assert!(!legal(&g, &ask, &[(x, a), (y, a)]) && !legal(&g, &ask, &[(x, b), (y, b)]));
        assert!(legal(&g, &ask, &[]) && legal(&g, &ask, &[(x, a)]) && legal(&g, &ask, &[(x, a), (y, b)]));
    }

    let (mut g, ids) = game(&[(&BAIT, P0), (&BEAR, P1), (&BEAR, P1)]);
    let (bait, x, y) = (ids[0], ids[1], ids[2]);
    limit(&mut g, bait);
    let ask = declare(&mut g, &[], &[bait]);
    assert!(!legal(&g, &ask, &[]) && !legal(&g, &ask, &[(x, bait), (y, bait)]) && legal(&g, &ask, &[(y, bait)]));

    let (mut g, ids) = game(&[(&MENACE_BAIT, P0), (&BEAR, P1), (&BEAR, P1)]);
    limit(&mut g, ids[0]);
    assert!(attack(&mut g, &[], &[ids[0]]).is_none());
}

/// A resolved "all creatures able to block target creature this turn do so" (CR 509.1c, 611.2c,
/// `LastingRuleKind::MustBlockTheOneNamed`): one requirement for each such effect and each creature able to block the creature
/// named, one that arrived after the effect began included, and none of a tapped creature or about another attacker. A named
/// creature nobody can block is required nothing.
#[test]
fn a_resolved_rule_that_creatures_block_the_one_named_takes_in_a_creature_that_arrives_later() {
    for effects in [1usize, 2] {
        let (mut g, ids) = game(&[(&BEAR, P0), (&BEAR, P0), (&BEAR, P1), (&BEAR, P1)]);
        let (named, other, x, tapped) = (ids[0], ids[1], ids[2], ids[3]);
        g.state.update_obj(tapped, |o| o.tapped = true);
        let card = g.cards.id_of(&RULE_LURE);
        for _ in 0..effects { put_block_effect(&mut g, named, named, EffectKind::LastingRule { card, index: 0, about: Target::Object(named), value: 0 }); }
        let bear = g.cards.id_of(&BEAR);
        let late = g.state.push_obj(Obj::new(bear, P1, Zone::BATTLEFIELD));
        g.state.zone_push(Zone::BATTLEFIELD, late);
        let ask = declare(&mut g, &[], &[named, other]);
        assert_eq!(rules(&ask).required.len(), 2 * effects);
        for blocker in [x, late] {
            let required = RequiredBlock { blocker: Some(blocker), attacker: Some(named), exactly_one: false };
            assert_eq!(rules(&ask).required.iter().filter(|&&r| r == required).count(), effects);
        }
        assert!(!legal(&g, &ask, &[]) && !legal(&g, &ask, &[(x, named)]) && !legal(&g, &ask, &[(x, named), (late, other)]));
        assert!(legal(&g, &ask, &[(x, named), (late, named)]));
    }
    let (mut g, ids) = game(&[(&FLYER, P0), (&BEAR, P0), (&BEAR, P1)]);
    let card = g.cards.id_of(&RULE_LURE);
    put_block_effect(&mut g, ids[0], ids[0], EffectKind::LastingRule { card, index: 0, about: Target::Object(ids[0]), value: 0 });
    let ask = declare(&mut g, &[], &[ids[0], ids[1]]);
    assert!(rules(&ask).required.is_empty() && legal(&g, &ask, &[]));
}

/// A resolved "creatures block this turn if able" (CR 509.1c, 611.2c, `LastingRuleKind::MustBlock`): one requirement for each such
/// effect and each creature that may block, one that arrived after the effect began included, obeyed by blocking any attacker, and none
/// of a tapped creature.
#[test]
fn a_resolved_rule_that_creatures_block_takes_in_a_creature_that_arrives_later() {
    for effects in [1usize, 2] {
        let (mut g, ids) = game(&[(&BEAR, P0), (&BEAR, P0), (&BEAR, P1), (&BEAR, P1)]);
        let (a, b, x, tapped) = (ids[0], ids[1], ids[2], ids[3]);
        g.state.update_obj(tapped, |o| o.tapped = true);
        let card = g.cards.id_of(&RULE_BLOCKS);
        for _ in 0..effects { put_block_effect(&mut g, a, a, EffectKind::LastingRule { card, index: 1, about: Target::None, value: 0 }); }
        let bear = g.cards.id_of(&BEAR);
        let late = g.state.push_obj(Obj::new(bear, P1, Zone::BATTLEFIELD));
        g.state.zone_push(Zone::BATTLEFIELD, late);
        let ask = declare(&mut g, &[], &[a, b]);
        assert_eq!(rules(&ask).required.len(), 2 * effects);
        assert!(!legal(&g, &ask, &[]));
        assert!(!legal(&g, &ask, &[(x, a)]) && !legal(&g, &ask, &[(late, a)]));
        assert!(legal(&g, &ask, &[(x, a), (late, a)]) && legal(&g, &ask, &[(x, b), (late, a)]));
    }
}

fn put_block_effect(g: &mut Game, source: ObjectId, affected: ObjectId, kind: EffectKind) {
    let timestamp = g.state.timestamp();
    g.state.effect_push(ContinuousEffect { source, controller: P1, timestamp, affected, kind, duration: Duration::EndOfTurn, words: Words::NONE });
}

#[test]
fn printed_block_allowances_are_additive_and_unlimited() {
    for (def, expected) in [(&BEAR, 1), (&TWO_BLOCKS, 2), (&ANY_BLOCKS, u32::MAX)] {
        let (mut g, ids) = game(&[(&BEAR, P0), (&BEAR, P0), (&BEAR, P0), (def, P1)]);
        let ask = declare(&mut g, &[], &ids[..3]);
        assert_eq!(rules(&ask).capacity_of(ids[3]), expected);
        assert_eq!(legal(&g, &ask, &[(ids[3], ids[0]), (ids[3], ids[1])]), expected >= 2);
        assert_eq!(legal(&g, &ask, &[(ids[3], ids[0]), (ids[3], ids[1]), (ids[3], ids[2])]), expected >= 3);
    }
    let (mut g, ids) = game(&[(&BEAR, P0), (&BEAR, P0), (&BEAR, P0), (&TWO_BLOCKS, P1), (&SHARED_BLOCKS, P1)]);
    let ask = declare(&mut g, &[], &ids[..3]);
    assert_eq!(rules(&ask).capacity_of(ids[3]), 3);
    assert!(legal(&g, &ask, &[(ids[3], ids[0]), (ids[3], ids[1]), (ids[3], ids[2])]));
}

#[test]
fn dynamic_allowance_reads_current_holder_and_is_lost_with_its_ability() {
    for (damage, copied, lost, expected) in [(0, false, false, 1), (1, false, false, 2), (1, true, false, 2), (1, true, true, 1)] {
        let def = if copied { &BEAR } else { &DYNAMIC_BLOCKS };
        let (mut g, ids) = game(&[(&BEAR, P0), (&BEAR, P0), (def, P1)]);
        let holder = ids[2];
        if copied { let card = g.cards.id_of(&DYNAMIC_BLOCKS); g.state.update_obj(holder, |o| o.copy = Some(Copiable::of(card))); }
        g.state.update_obj(holder, |o| o.damage = damage);
        if lost { put_block_effect(&mut g, holder, holder, EffectKind::LoseAllAbilities); }
        let ask = declare(&mut g, &[], &ids[..2]);
        assert_eq!(rules(&ask).capacity_of(holder), expected, "damage={damage}, copied={copied}, lost={lost}");
    }
}

#[test]
fn abilities_and_separate_rules_respond_differently_to_ability_loss_and_copy() {
    for (mode, expected) in [("lost", 1), ("copied", 2), ("gained", 2), ("gained_lost", 1), ("lost_gained", 2), ("independent", 2), ("source_lost", 1), ("rule", 2)] {
        let (mut g, ids) = game(&[(&BEAR, P0), (&BEAR, P0), (if mode == "lost" { &TWO_BLOCKS } else { &BEAR }, P1), (if matches!(mode, "independent" | "source_lost") { &SHARED_BLOCKS } else { &BEAR }, P1)]);
        let (blocker, source) = (ids[2], ids[3]);
        match mode {
            "lost" => put_block_effect(&mut g, blocker, blocker, EffectKind::LoseAllAbilities),
            "copied" => { let card = g.cards.id_of(&TWO_BLOCKS); g.state.update_obj(blocker, |o| o.copy = Some(Copiable::of(card))); },
            "gained" => { let card = g.cards.id_of(&GRANT_BLOCKS); put_block_effect(&mut g, blocker, blocker, EffectKind::AddAbility(AbilityRef::delayed(card, 0))); },
            "gained_lost" | "lost_gained" => {
                let card = g.cards.id_of(&GRANT_BLOCKS);
                let gain = EffectKind::AddAbility(AbilityRef::delayed(card, 0));
                if mode == "gained_lost" { put_block_effect(&mut g, blocker, blocker, gain); put_block_effect(&mut g, blocker, blocker, EffectKind::LoseAllAbilities); }
                else { put_block_effect(&mut g, blocker, blocker, EffectKind::LoseAllAbilities); put_block_effect(&mut g, blocker, blocker, gain); }
            },
            "independent" => put_block_effect(&mut g, blocker, blocker, EffectKind::LoseAllAbilities),
            "source_lost" => put_block_effect(&mut g, source, source, EffectKind::LoseAllAbilities),
            "rule" => { let card = g.cards.id_of(&RULE_BLOCKS); put_block_effect(&mut g, source, source, EffectKind::LastingRule { card, index: 0, about: Target::None, value: 0 }); put_block_effect(&mut g, blocker, blocker, EffectKind::LoseAllAbilities); },
            _ => unreachable!(),
        }
        let ask = declare(&mut g, &[], &ids[..2]);
        assert_eq!(rules(&ask).capacity_of(blocker), expected, "{mode}");
    }
}

#[test]
fn blocking_two_creatures_produces_one_blocks_and_two_blocks_a_creature_events() {
    let (mut g, ids) = game(&[(&BEAR, P0), (&GOBLIN_ATTACKER, P0), (&BLOCK_WITNESS, P1)]);
    let ask = declare(&mut g, &[], &ids[..2]);
    g.answer(ask.id, P1, Answer::Block(vec![(ids[2], ids[0]), (ids[2], ids[1])])).unwrap();
    g.run();
    if let Some(request) = g.pending().cloned()
        && let RequestKind::OrderTriggers { sources, .. } = &request.kind
    {
        g.answer(request.id, request.player, Answer::Order((0..sources.len() as u32).collect())).unwrap();
        g.run();
    }
    assert_eq!(g.state.stack.len(), 2, "the unqualified block trigger and the second, Goblin-specific trigger both fire");
    let events: Vec<_> = g.log.iter().filter_map(|r| match r.event { Event::Blocks { blocker, attacker, declared, .. } if blocker == ids[2] => Some((attacker, declared)), _ => None }).collect();
    assert_eq!(events, vec![(ids[0], true), (ids[1], false)]);
}

/// CR 509.1b, 611.2c: "can't block [this creature] this turn" bars one pair alone. That blocker may block another attacker and
/// another blocker that attacker, and neither creature's losing its abilities ends it.
#[test]
fn a_creature_that_cant_block_one_attacker_blocks_any_other() {
    let (mut g, ids) = game(&[(&BEAR, P0), (&BEAR, P0), (&BEAR, P1), (&BEAR, P1)]);
    let [barred, other, blocker, free] = ids[..] else { unreachable!() };
    put_block_effect(&mut g, barred, blocker, EffectKind::CantBlockAttacker(barred));
    put_block_effect(&mut g, barred, barred, EffectKind::LoseAllAbilities);
    put_block_effect(&mut g, blocker, blocker, EffectKind::LoseAllAbilities);
    let ask = declare(&mut g, &[], &[barred, other]);
    assert!(!legal(&g, &ask, &[(blocker, barred)]));
    assert!(legal(&g, &ask, &[(blocker, other)]));
    assert!(legal(&g, &ask, &[(free, barred)]));
    assert!(legal(&g, &ask, &[(blocker, other), (free, barred)]));
}
