//! Goad (CR 701.15) and "attacks that player this combat if able" (CR 508.1d) are effects, not abilities: a creature under
//! one that then loses all its abilities (CR 613.1f, a later timestamp) still attacks each combat if able. A gained "this
//! creature attacks each combat if able" (`EffectKind::MustAttack`, Carnage's) is an ability, and is lost. Another permanent's static
//! "enchanted creature attacks each combat if able" (`CardDef::attack_requirements`) is a rule of that permanent's, and no
//! ability of the creature's (CR 613.11). Over test cards.

use crate::{Game, Setup};
use cantrip_api::*;

const P0: PlayerId = PlayerId(0);
const P1: PlayerId = PlayerId(1);

static FILLER: CardDef = CardDef { name: "Attack Effect Test Filler", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };
static BEAR: CardDef =
    CardDef { name: "Attack Effect Test Bear", types: TypeSet::of(&[CardType::Creature]), power: Some(2), toughness: Some(2), ..CardDef::BLANK };

fn table() -> &'static CardTable {
    Box::leak(Box::new(CardTable::new([&FILLER, &BEAR])))
}

/// P0's Bear under `kind` from P1, then losing all its abilities: the most requirements P0's declaration must obey.
fn required_after_losing_abilities(kind: EffectKind) -> u32 {
    let table = table();
    let deck = vec![table.id_of(&FILLER); 30];
    let mut g = Game::new(table, &Setup { decks: vec![deck.clone(), deck], ..Default::default() });
    g.verify = true;
    let bear = g.state.push_obj(Obj::new(table.id_of(&BEAR), P0, Zone::BATTLEFIELD));
    g.state.zone_push(Zone::BATTLEFIELD, bear);
    for (controller, kind) in [(P1, kind), (P1, EffectKind::LoseAllAbilities)] {
        let timestamp = g.state.timestamp();
        g.state.effect_push(ContinuousEffect { source: bear, controller, timestamp, affected: bear, kind, duration: Duration::EndOfTurn, words: Words::NONE });
    }
    for _ in 0..200 {
        g.run();
        let request = g.pending().cloned().expect("a question");
        if let RequestKind::DeclareAttackers { requirements, .. } = &request.kind {
            return requirements.most;
        }
        let answer = match &request.kind {
            RequestKind::Priority { .. } => Answer::Pass,
            other => panic!("unexpected question {other:?}"),
        };
        g.answer(request.id, request.player, answer).unwrap();
    }
    panic!("no declaration of attackers");
}

#[test]
fn a_goaded_creature_that_loses_its_abilities_is_still_goaded() {
    // A game of two: attacking the goader, the only opponent, obeys "attack"; "a player other than the goader" can't be obeyed.
    assert_eq!(required_after_losing_abilities(EffectKind::Goaded), 1);
}

#[test]
fn a_creature_that_must_attack_a_player_and_loses_its_abilities_still_must() {
    assert_eq!(required_after_losing_abilities(EffectKind::MustAttackAt(Target::Player(P1))), 1);
}

#[test]
fn a_gained_attacks_each_combat_ability_is_lost_with_the_others() {
    assert_eq!(required_after_losing_abilities(EffectKind::MustAttack), 0);
}

/// "Enchanted creature attacks each combat if able", as an Aura prints it.
static MUST_ATTACK_AURA: CardDef = CardDef {
    name: "Attack Effect Test Aura",
    types: TypeSet::of(&[CardType::Enchantment]),
    subtypes: SubtypeSet::of(&[Subtype::Aura]),
    enchant: Some(target(|_, _, t| matches!(t, Target::Object(_)))),
    attack_requirements: &[|q, asker, creature| q.obj(asker.source).attached_to == Some(creature)],
    ..CardDef::BLANK
};

/// P0 with two Bears, `auras` Auras on the first, and the first Bear or the Auras having lost all abilities: the requirements
/// of P0's declaration, each on the first Bear.
fn required_by_auras(auras: usize, bear_loses: bool, auras_lose: bool) -> usize {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, &BEAR, &MUST_ATTACK_AURA])));
    let deck = vec![table.id_of(&FILLER); 30];
    let mut g = Game::new(table, &Setup { decks: vec![deck.clone(), deck], ..Default::default() });
    g.verify = true;
    let put = |g: &mut Game, def: &'static CardDef, on: Option<ObjectId>| {
        let mut obj = Obj::new(table.id_of(def), P0, Zone::BATTLEFIELD);
        obj.attached_to = on;
        let id = g.state.push_obj(obj);
        g.state.zone_push(Zone::BATTLEFIELD, id);
        id
    };
    let bear = put(&mut g, &BEAR, None);
    put(&mut g, &BEAR, None);
    let on_it: Vec<ObjectId> = (0..auras).map(|_| put(&mut g, &MUST_ATTACK_AURA, Some(bear))).collect();
    let losing = on_it.into_iter().filter(|_| auras_lose).chain(bear_loses.then_some(bear));
    for affected in losing {
        let timestamp = g.state.timestamp();
        let kind = EffectKind::LoseAllAbilities;
        g.state.effect_push(ContinuousEffect { source: affected, controller: P1, timestamp, affected, kind, duration: Duration::EndOfTurn, words: Words::NONE });
    }
    for _ in 0..200 {
        g.run();
        let request = g.pending().cloned().expect("a question");
        if let RequestKind::DeclareAttackers { requirements, .. } = &request.kind {
            assert!(requirements.required.iter().all(|r| r.attacker == bear && r.aim == AttackAim::Anything), "only the enchanted creature");
            assert_eq!(requirements.most as usize, requirements.required.len(), "attacking obeys them all");
            return requirements.required.len();
        }
        let answer = match &request.kind {
            RequestKind::Priority { .. } => Answer::Pass,
            other => panic!("unexpected question {other:?}"),
        };
        g.answer(request.id, request.player, answer).unwrap();
    }
    panic!("no declaration of attackers");
}

#[test]
fn each_aura_that_says_its_creature_attacks_is_one_requirement_on_that_creature_alone() {
    assert_eq!(required_by_auras(0, false, false), 0);
    assert_eq!(required_by_auras(1, false, false), 1);
    assert_eq!(required_by_auras(2, false, false), 2);
}

#[test]
fn an_enchanted_creature_that_loses_its_abilities_must_still_attack_and_an_aura_that_loses_its_own_requires_nothing() {
    assert_eq!(required_by_auras(1, true, false), 1);
    assert_eq!(required_by_auras(1, false, true), 0);
}

const P2: PlayerId = PlayerId(2);

/// A game of three P0 begins, with P1's Bear under "attacks P2 during its controller's next turn if able" from turn 1 (P0's),
/// and P0 taking the Bear for good during turn 1 with `stolen`: each declaration of attackers through turn 7 - its turn,
/// whose it was and the most requirements it had to obey - and how many effects are left after turn 6's cleanup.
fn next_turn_requirements(stolen: bool) -> (Vec<(u32, PlayerId, u32)>, usize) {
    let table = table();
    let deck = vec![table.id_of(&FILLER); 30];
    let mut g = Game::new(table, &Setup { decks: vec![deck.clone(), deck.clone(), deck], ..Default::default() });
    g.verify = true;
    let bear = g.state.push_obj(Obj::new(table.id_of(&BEAR), if stolen { P0 } else { P1 }, Zone::BATTLEFIELD));
    g.state.zone_push(Zone::BATTLEFIELD, bear);
    let timestamp = g.state.timestamp();
    let kind = EffectKind::MustAttackAt(Target::Player(P2));
    g.state.effect_push(ContinuousEffect { source: bear, controller: P0, timestamp, affected: bear, kind, duration: Duration::DuringControllersNextTurn(1), words: Words::NONE });
    let mut seen = Vec::new();
    let mut left = usize::MAX;
    for _ in 0..1000 {
        g.run();
        let request = g.pending().cloned().expect("a question");
        let turn = g.state.turn.number;
        if turn == 7 {
            left = g.state.effects.len();
            break;
        }
        let answer = match &request.kind {
            RequestKind::Priority { .. } => Answer::Pass,
            RequestKind::DeclareAttackers { requirements, .. } => {
                seen.push((turn, request.player, requirements.most));
                Answer::Attack(requirements.suggested.clone())
            }
            RequestKind::DeclareBlockers { .. } => Answer::Block(Vec::new()),
            RequestKind::DiscardToHandSize { count, hand } => Answer::Cards(hand.iter().copied().take(*count as usize).collect()),
            other => panic!("unexpected question {other:?}"),
        };
        g.answer(request.id, request.player, answer).unwrap();
    }
    (seen, left)
}

/// CR 611.2a: P1's Bear must attack P2 during P1's next turn (turn 2) and in no other - not in P1's turn 5 - and the effect
/// is gone once every player has begun a turn since it began (P0's turn 4).
#[test]
fn a_requirement_during_its_controllers_next_turn_applies_in_that_turn_alone() {
    let (seen, left) = next_turn_requirements(false);
    assert_eq!(seen, vec![(2, P1, 1), (5, P1, 0)]);
    assert_eq!(left, 0);
}

/// Gideon, Battle-Forged's ruling: a creature that changes controllers before its controller's next turn is under the
/// requirement during its new controller's next turn. P0 controls the Bear in turn 1, the turn the effect began in, which
/// is never that turn; P0's turn 4 is.
#[test]
fn a_requirement_during_its_controllers_next_turn_follows_a_change_of_control() {
    let (seen, _) = next_turn_requirements(true);
    assert_eq!(seen, vec![(1, P0, 0), (4, P0, 1)]);
}

static HASTY: CardDef = CardDef {
    name: "Attack Effect Test Hasty",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    keywords: Keywords::of(&[Keyword::Haste, Keyword::Vigilance]),
    ..CardDef::BLANK
};

/// P2's hasty Bear is P1's until P2's next turn, under "attacks P0 during its controller's next turn if able" from turn 1.
/// P1's turn 2 is its controller's next turn, and it must attack P0 then. P2 gets it back as turn 3 begins: the ruling
/// moves the requirement to a new controller only on a change of control before the creature has had its chance to
/// attack, so P2's turn 3 is not under it (CR 611.2a: the duration is over with that turn).
#[test]
fn a_requirement_during_its_controllers_next_turn_is_spent_with_that_turn_whoever_controls_it_next() {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, &BEAR, &HASTY])));
    let deck = vec![table.id_of(&FILLER); 30];
    let mut g = Game::new(table, &Setup { decks: vec![deck.clone(), deck.clone(), deck], ..Default::default() });
    g.verify = true;
    let bear = g.state.push_obj(Obj::new(table.id_of(&HASTY), P2, Zone::BATTLEFIELD));
    g.state.zone_push(Zone::BATTLEFIELD, bear);
    {
        let mut cx = crate::Cx { g: &mut g, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        cantrip_api::Game::add_effect(&mut cx, bear, bear, EffectKind::Control(P1), Duration::UntilNextTurnOf(P2));
    }
    let timestamp = g.state.timestamp();
    let kind = EffectKind::MustAttackAt(Target::Player(P0));
    g.state.effect_push(ContinuousEffect { source: bear, controller: P0, timestamp, affected: bear, kind, duration: Duration::DuringControllersNextTurn(1), words: Words::NONE });
    let mut seen = Vec::new();
    for _ in 0..1000 {
        g.run();
        let request = g.pending().cloned().expect("a question");
        let turn = g.state.turn.number;
        if turn == 4 {
            break;
        }
        let answer = match &request.kind {
            RequestKind::Priority { .. } => Answer::Pass,
            RequestKind::DeclareAttackers { requirements, .. } => {
                seen.push((turn, request.player, requirements.most));
                Answer::Attack(requirements.suggested.clone())
            }
            RequestKind::DeclareBlockers { .. } => Answer::Block(Vec::new()),
            RequestKind::DiscardToHandSize { count, hand } => Answer::Cards(hand.iter().copied().take(*count as usize).collect()),
            other => panic!("unexpected question {other:?}"),
        };
        g.answer(request.id, request.player, answer).unwrap();
    }
    assert_eq!(seen, vec![(2, P1, 1), (3, P2, 0)]);
}

/// P1's Bear is P2's until P2's next turn, under "attacks P0 during its controller's next turn if able" from turn 1 (P0's).
/// P2's next turn would be turn 3, but P1 gets the Bear back as turn 3 begins, before its chance to attack: the ability
/// then applies during its new controller's next turn (Gideon, Battle-Forged's ruling) - P1's turn 5, though P1's turn 2
/// came before P1 had the Bear.
#[test]
fn a_requirement_during_its_controllers_next_turn_moves_to_a_new_controller_whose_turn_already_passed() {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, &BEAR, &HASTY])));
    let deck = vec![table.id_of(&FILLER); 30];
    let mut g = Game::new(table, &Setup { decks: vec![deck.clone(), deck.clone(), deck], ..Default::default() });
    g.verify = true;
    let bear = g.state.push_obj(Obj::new(table.id_of(&BEAR), P1, Zone::BATTLEFIELD));
    g.state.zone_push(Zone::BATTLEFIELD, bear);
    {
        let mut cx = crate::Cx { g: &mut g, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        cantrip_api::Game::add_effect(&mut cx, bear, bear, EffectKind::Control(P2), Duration::UntilNextTurnOf(P2));
    }
    let timestamp = g.state.timestamp();
    let kind = EffectKind::MustAttackAt(Target::Player(P0));
    g.state.effect_push(ContinuousEffect { source: bear, controller: P0, timestamp, affected: bear, kind, duration: Duration::DuringControllersNextTurn(1), words: Words::NONE });
    let mut seen = Vec::new();
    for _ in 0..2000 {
        g.run();
        let request = g.pending().cloned().expect("a question");
        let turn = g.state.turn.number;
        if turn == 6 {
            break;
        }
        let answer = match &request.kind {
            RequestKind::Priority { .. } => Answer::Pass,
            RequestKind::DeclareAttackers { requirements, eligible, .. } => {
                seen.push((turn, request.player, eligible.contains(&bear), requirements.most));
                Answer::Attack(requirements.suggested.clone())
            }
            RequestKind::DeclareBlockers { .. } => Answer::Block(Vec::new()),
            RequestKind::DiscardToHandSize { count, hand } => Answer::Cards(hand.iter().copied().take(*count as usize).collect()),
            other => panic!("unexpected question {other:?}"),
        };
        g.answer(request.id, request.player, answer).unwrap();
    }
    assert!(seen.contains(&(5, P1, true, 1)), "{seen:?}");
    // P1's turn 2, before P1 had it back, asked nothing of it.
    assert!(!seen.iter().any(|s| s.0 == 2 && s.3 > 0), "{seen:?}");
}

fn creatures_of_the_player_named(q: &dyn Query, _: &Asker, about: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature) && about.player() == Some(q.controller(id))
}
static WALKER: CardDef = CardDef { name: "Attack Effect Test Walker", types: TypeSet::of(&[CardType::Planeswalker]), loyalty: Some(5), ..CardDef::BLANK };
static CALL: CardDef = CardDef {
    name: "Attack Effect Test Call",
    types: TypeSet::of(&[CardType::Sorcery]),
    lasting_rules: &[LastingRule {
        text: "During target player's next turn, creatures that player controls attack you if able.",
        rule: LastingRuleKind::MustAttackYou,
        applies: creatures_of_the_player_named,
    }],
    ..CardDef::BLANK
};

/// "During target player's next turn, creatures that player controls attack you if able" (CR 508.1d, 611.2c): in a game of three P0
/// says it of P1. P1's Bear must attack P0 in turn 2 - nobody else, and not P0's planeswalker - P2's Bear nothing in turn 3, and
/// P1's nothing in turn 5.
#[test]
fn a_rule_that_creatures_attack_you_during_a_players_next_turn_asks_for_an_attack_on_you_alone() {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, &BEAR, &WALKER, &CALL])));
    let deck = vec![table.id_of(&FILLER); 30];
    let mut g = Game::new(table, &Setup { decks: vec![deck.clone(), deck.clone(), deck], ..Default::default() });
    g.verify = true;
    let mut put = |def: &'static CardDef, player: PlayerId| {
        let id = g.state.push_obj(Obj::new(table.id_of(def), player, Zone::BATTLEFIELD));
        g.state.zone_push(Zone::BATTLEFIELD, id);
        id
    };
    let (bear, _, walker) = (put(&BEAR, P1), put(&BEAR, P2), put(&WALKER, P0));
    {
        let mut cx = crate::Cx { g: &mut g, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        crate::counters::put(&mut cx, walker, CounterKind::Loyalty, 5, P0, crate::counters::How::Effect);
        let call = crate::actions::stack_item(StackKind::Spell, walker, AbilityRef::spell(table.id_of(&CALL)), P0, &[]);
        cantrip_api::Game::add_lasting_rule(&mut cx, &call, 0, Target::Player(P1), Duration::DuringNextTurnOf(P1));
    }
    let mut seen = Vec::new();
    for _ in 0..1000 {
        g.run();
        let request = g.pending().cloned().expect("a question");
        let turn = g.state.turn.number;
        if turn == 6 {
            break;
        }
        let answer = match &request.kind {
            RequestKind::Priority { .. } => Answer::Pass,
            RequestKind::DeclareAttackers { requirements, .. } => {
                seen.push((turn, request.player, requirements.most));
                if turn == 2 {
                    assert_eq!(requirements.suggested, vec![(bear, Target::Player(P0))]);
                    for wrong in [Vec::new(), vec![(bear, Target::Player(P2))], vec![(bear, Target::Object(walker))]] {
                        assert!(g.answer(request.id, request.player, Answer::Attack(wrong)).is_err());
                    }
                }
                Answer::Attack(requirements.suggested.clone())
            }
            RequestKind::DeclareBlockers { .. } => Answer::Block(Vec::new()),
            RequestKind::DiscardToHandSize { count, hand } => Answer::Cards(hand.iter().copied().take(*count as usize).collect()),
            other => panic!("unexpected question {other:?}"),
        };
        g.answer(request.id, request.player, answer).unwrap();
    }
    assert_eq!(seen, vec![(2, P1, 1), (3, P2, 0), (5, P1, 0)]);
}

static CHALLENGER: CardDef = CardDef {
    name: "Attack Effect Test Challenger",
    types: TypeSet::of(&[CardType::Planeswalker]),
    loyalty: Some(5),
    lasting_rules: &[LastingRule {
        text: "During target opponent's next turn, creatures that player controls attack this planeswalker if able.",
        rule: LastingRuleKind::MustAttackThis,
        applies: creatures_of_the_player_named,
    }],
    ..CardDef::BLANK
};

/// "During target opponent's next turn, creatures that player controls attack [this permanent] if able" (CR 508.1d, 611.2c): P1's Bear
/// must attack the permanent whose ability said so, not P0 and not P0's other planeswalker. Once it has left the battlefield nothing
/// is asked.
#[test]
fn a_rule_that_creatures_attack_this_permanent_asks_for_an_attack_on_it_alone_while_it_is_there() {
    for leaves in [false, true] {
        let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, &BEAR, &WALKER, &CHALLENGER])));
        let deck = vec![table.id_of(&FILLER); 30];
        let mut g = Game::new(table, &Setup { decks: vec![deck.clone(), deck], ..Default::default() });
        let mut put = |def: &'static CardDef, player: PlayerId| {
            let id = g.state.push_obj(Obj::new(table.id_of(def), player, Zone::BATTLEFIELD));
            g.state.zone_push(Zone::BATTLEFIELD, id);
            id
        };
        let (bear, walker, challenger) = (put(&BEAR, P1), put(&WALKER, P0), put(&CHALLENGER, P0));
        {
            let mut cx = crate::Cx { g: &mut g, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
            for id in [walker, challenger] {
                crate::counters::put(&mut cx, id, CounterKind::Loyalty, 5, P0, crate::counters::How::Effect);
            }
            let call = crate::actions::stack_item(StackKind::Spell, challenger, AbilityRef::spell(table.id_of(&CHALLENGER)), P0, &[]);
            cantrip_api::Game::add_lasting_rule(&mut cx, &call, 0, Target::Player(P1), Duration::DuringNextTurnOf(P1));
            if leaves {
                cantrip_api::Game::exile(&mut cx, challenger);
            }
        }
        let mut seen = Vec::new();
        for _ in 0..1000 {
            g.run();
            let request = g.pending().cloned().expect("a question");
            let turn = g.state.turn.number;
            if turn == 5 {
                break;
            }
            let answer = match &request.kind {
                RequestKind::Priority { .. } => Answer::Pass,
                RequestKind::DeclareAttackers { requirements, .. } => {
                    seen.push((turn, request.player, requirements.most));
                    if turn == 2 && !leaves {
                        assert_eq!(requirements.suggested, vec![(bear, Target::Object(challenger))]);
                        for wrong in [Vec::new(), vec![(bear, Target::Player(P0))], vec![(bear, Target::Object(walker))]] {
                            assert!(g.answer(request.id, request.player, Answer::Attack(wrong)).is_err());
                        }
                    }
                    Answer::Attack(requirements.suggested.clone())
                }
                RequestKind::DeclareBlockers { .. } => Answer::Block(Vec::new()),
                RequestKind::DiscardToHandSize { count, hand } => Answer::Cards(hand.iter().copied().take(*count as usize).collect()),
                other => panic!("unexpected question {other:?}"),
            };
            g.answer(request.id, request.player, answer).unwrap();
        }
        assert_eq!(seen, vec![(2, P1, u32::from(!leaves)), (4, P1, 0)], "leaves: {leaves}");
    }
}

/// "[This creature] attacks an opponent with the most life among your opponents each combat if able" (Galactus, Devourer of Worlds).
static HUNGRY: CardDef = CardDef {
    name: "Attack Effect Test Hungry",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    attack_requirements_on_players: &[|q, me, creature, player| {
        let life = |p| q.state().player(p).life;
        creature == me.source && q.state().opponents(me.controller).all(|p| life(p) <= life(player))
    }],
    ..CardDef::BLANK
};
/// "Creatures can't attack you unless their controller pays {2} for each."
static TAX: CardDef = CardDef {
    name: "Attack Effect Test Tax",
    types: TypeSet::of(&[CardType::Enchantment]),
    attack_costs: &[|_, me, _, at| (at == Target::Player(me.controller)).then_some(ManaCost { generic: 2, ..ManaCost::ZERO })],
    ..CardDef::BLANK
};

/// P0's first declaration of attackers in a game of three with the Hungry creature and P0's Bear, P1's planeswalker, P0 at 50 life
/// and P1 and P2 at `life`, once `also` has been done to the Hungry creature: the most requirements to obey, whether it may stay
/// home, and what it may attack alone. None when no attackers are declared, nothing being able to attack.
fn hungry(life: [i32; 2], bear: bool, also: impl Fn(&mut Game, ObjectId)) -> Option<(u32, bool, Vec<Target>)> {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, &BEAR, &WALKER, &HUNGRY, &TAX])));
    let deck = vec![table.id_of(&FILLER); 30];
    let mut g = Game::new(table, &Setup { decks: vec![deck.clone(), deck.clone(), deck], ..Default::default() });
    g.verify = true;
    let hungry = put_for(&mut g, &HUNGRY, P0);
    if bear {
        put_for(&mut g, &BEAR, P0);
    }
    let walker = put_for(&mut g, &WALKER, P1);
    {
        let mut cx = crate::Cx { g: &mut g, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        crate::counters::put(&mut cx, walker, CounterKind::Loyalty, 5, P1, crate::counters::How::Effect);
    }
    for (player, life) in [(P0, 50), (P1, life[0]), (P2, life[1])] {
        g.state.update_player(player, |p| p.life = life);
    }
    also(&mut g, hungry);
    for _ in 0..200 {
        g.run();
        let request = g.pending().cloned().expect("a question");
        if g.state.turn.number > 1 {
            return None;
        }
        if let RequestKind::DeclareAttackers { eligible, players, planeswalkers, requirements, costs, .. } = &request.kind {
            let targets: Vec<Target> = players.iter().map(|&p| Target::Player(p)).chain(planeswalkers.iter().map(|&w| Target::Object(w))).collect();
            let legal = |attacks: &[(ObjectId, Target)]| requirements.judge(eligible, &targets, costs, attacks, false).complete;
            return Some((requirements.most, legal(&[]), targets.iter().copied().filter(|&at| legal(&[(hungry, at)])).collect()));
        }
        let answer = match &request.kind {
            RequestKind::Priority { .. } => Answer::Pass,
            RequestKind::DiscardToHandSize { count, hand } => Answer::Cards(hand.iter().copied().take(*count as usize).collect()),
            other => panic!("unexpected question {other:?}"),
        };
        g.answer(request.id, request.player, answer).unwrap();
    }
    panic!("no declaration of attackers and no second turn");
}

fn put_for(g: &mut Game, def: &'static CardDef, player: PlayerId) -> ObjectId {
    let id = g.state.push_obj(Obj::new(g.cards.id_of(def), player, Zone::BATTLEFIELD));
    g.state.zone_push(Zone::BATTLEFIELD, id);
    id
}

fn under(g: &mut Game, affected: ObjectId, controller: PlayerId, kind: EffectKind) {
    let timestamp = g.state.timestamp();
    g.state.effect_push(ContinuousEffect { source: affected, controller, timestamp, affected, kind, duration: Duration::EndOfTurn, words: Words::NONE });
}

const ON_P1: Target = Target::Player(P1);
const ON_P2: Target = Target::Player(P2);

/// CR 508.1d: the opponent with the most life must be attacked, not another, nor that player's planeswalker; tied, either will do,
/// and it is one requirement. The creature beside it is asked nothing, and P0's own 50 life is no opponent's.
#[test]
fn a_creature_that_attacks_an_opponent_with_the_most_life_may_attack_any_of_those_tied() {
    assert_eq!(hungry([20, 21], true, |_, _| ()), Some((1, false, vec![ON_P2])));
    assert_eq!(hungry([21, 20], true, |_, _| ()), Some((1, false, vec![ON_P1])));
    assert_eq!(hungry([20, 20], true, |_, _| ()), Some((1, false, vec![ON_P1, ON_P2])));
}

/// Goaded besides (CR 701.15b): each attack obeys what it obeys, and only the most will do.
#[test]
fn a_creature_that_attacks_an_opponent_with_the_most_life_and_is_goaded_obeys_the_most_of_all_it_is_under() {
    // Tied, goaded by P1: P2 obeys all three - attack, not P1, one of the two; P1 obeys two.
    assert_eq!(hungry([20, 20], false, |g, id| under(g, id, P1, EffectKind::Goaded)), Some((3, false, vec![ON_P2])));
    // P1, who goaded it, has the most: attacking P1 obeys "attack" and "P1", attacking P2 "attack" and "not P1".
    assert_eq!(hungry([21, 20], false, |g, id| under(g, id, P1, EffectKind::Goaded)), Some((2, false, vec![ON_P1, ON_P2])));
    // Goaded by both, tied: either obeys "attack" twice, "not the other" and the named player.
    let both = |g: &mut Game, id| [P1, P2].into_iter().for_each(|p| under(g, id, p, EffectKind::Goaded));
    assert_eq!(hungry([20, 20], false, both), Some((4, false, vec![ON_P1, ON_P2])));
}

/// A cost to attack is never paid to obey a requirement (CR 508.1d): with P1 taxed and alone at the most life nothing is required,
/// and with P2 tied, untaxed, an attack is - on P2, or on P1 for whoever pays.
#[test]
fn a_creature_that_attacks_an_opponent_with_the_most_life_need_not_pay_to_attack_them() {
    let tax = |g: &mut Game, _| {
        put_for(g, &TAX, P1);
    };
    let (most, home, on) = hungry([21, 20], false, tax).unwrap();
    assert_eq!((most, home, on.len()), (0, true, 3));
    assert_eq!(hungry([20, 20], false, tax), Some((1, false, vec![ON_P1, ON_P2])));
}

/// Kept from attacking it is asked nothing (CR 508.1c-d); without its abilities the requirement is gone, its own as it
/// is (CR 613.1f); and a player who has left the game, whatever their life was, is no opponent any more (CR 800.4a).
#[test]
fn a_creature_that_attacks_an_opponent_with_the_most_life_is_asked_nothing_it_cannot_do() {
    assert_eq!(hungry([20, 21], false, |g, id| under(g, id, P1, EffectKind::CantAttack)), None);
    let (most, home, on) = hungry([20, 21], false, |g, id| under(g, id, P1, EffectKind::LoseAllAbilities)).unwrap();
    assert_eq!((most, home, on.len()), (0, true, 3));
    let poisoned = |g: &mut Game, _| {
        let mut cx = crate::Cx { g, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        crate::counters::put_on_player(&mut cx, P1, crate::counters::PlayerCounts { poison: 10, ..Default::default() }, P0);
    };
    assert_eq!(hungry([40, 20], false, poisoned), Some((1, false, vec![ON_P2])));
}
