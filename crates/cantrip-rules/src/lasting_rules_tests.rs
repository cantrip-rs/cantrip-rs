//! Rules a resolving spell or ability gives an open set of objects (CR 611.2c, `EffectKind::LastingRule`): asked again each
//! time they are read, so a creature that arrives after the effect began is under it, one that stops matching is not, and
//! one that loses its abilities still is; the source may be gone. Falter's "creatures without flying can't block this turn",
//! Goblin Diplomats' "each creature attacks this turn if able", Exhaustion's "creatures and lands target opponent controls
//! don't untap during their next untap step" (only in that player's untap step, and ended by it).
//! Beside them, the per-object "it doesn't untap during its controller's next untap step"
//! (`EffectKind::DoesntUntap`, Tangle's), which follows the permanent to a new controller (the Tamiyo, the Moon Sage ruling).
//! Over test cards.

use crate::turn::untap_step;
use crate::{Cx, Game, Setup};
use cantrip_api::*;

const P0: PlayerId = PlayerId(0);
const P1: PlayerId = PlayerId(1);

fn without_flying(q: &dyn Query, _: &Asker, _: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature) && !q.chars(id).has(Keyword::Flying)
}
fn creatures(q: &dyn Query, _: &Asker, _: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature)
}
/// "Creatures and lands [that player] controls."
fn creatures_and_lands_of(q: &dyn Query, _: &Asker, about: Target, id: ObjectId) -> bool {
    (q.chars(id).is(CardType::Creature) || q.chars(id).is(CardType::Land)) && about.player() == Some(q.controller(id))
}

/// "Each creature with power X", the X the rule's words fixed.
fn of_the_power_named(q: &dyn Query, _: &Asker, _: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature) && q.chars(id).power == Some(q.replacement_value() as i32)
}

fn the_named(_: &dyn Query, _: &Asker, about: Target, id: ObjectId) -> bool {
    about == Target::Object(id)
}

const CANT_BLOCK: u8 = 0;
const MUST_ATTACK: u8 = 1;
const DOESNT_UNTAP: u8 = 2;
const CANT_BE_BLOCKED: u8 = 3;
const POWER_X_CANT_BLOCK: u8 = 4;
const ONLY_THE_NAMED: u8 = 5;

static RULES: CardDef = CardDef {
    name: "Lasting Rule Test Rules",
    types: TypeSet::of(&[CardType::Instant]),
    lasting_rules: &[
        LastingRule { text: "Creatures without flying can't block this turn.", rule: LastingRuleKind::CantBlock, applies: without_flying },
        LastingRule { text: "Each creature attacks this turn if able.", rule: LastingRuleKind::MustAttack, applies: creatures },
        LastingRule {
            text: "Creatures and lands target opponent controls don't untap during their next untap step.",
            rule: LastingRuleKind::DoesntUntap,
            applies: creatures_and_lands_of,
        },
        LastingRule { text: "Creatures without flying can't be blocked this turn.", rule: LastingRuleKind::CantBeBlocked, applies: without_flying },
        LastingRule { text: "Each creature with power X can't block this turn.", rule: LastingRuleKind::CantBlock, applies: of_the_power_named },
        LastingRule { text: "Only the chosen creatures can attack during that combat phase.", rule: LastingRuleKind::OnlyTheNamedCanAttack, applies: the_named },
    ],
    ..CardDef::BLANK
};
static FILLER: CardDef = CardDef { name: "Lasting Rule Test Filler", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };
const fn creature(name: &'static str, keywords: Keywords) -> CardDef {
    CardDef { name, types: TypeSet::of(&[CardType::Creature]), power: Some(2), toughness: Some(2), keywords, ..CardDef::BLANK }
}
static BEAR: CardDef = creature("Lasting Rule Test Bear", Keywords::NONE);
static FLYER: CardDef = creature("Lasting Rule Test Flyer", Keywords::of(&[Keyword::Flying]));
const fn colored(name: &'static str, colors: ColorSet) -> CardDef {
    CardDef { colors: Some(colors), ..creature(name, Keywords::NONE) }
}
static BLACK: CardDef = colored("Lasting Rule Test Black", ColorSet::of(Color::Black));
static RED: CardDef = colored("Lasting Rule Test Red", ColorSet::of(Color::Red));
static BLACK_RED: CardDef = colored("Lasting Rule Test Black Red", ColorSet(ColorSet::of(Color::Black).0 | ColorSet::of(Color::Red).0));

/// "Black creatures you control."
fn black_of_yours(q: &dyn Query, asker: &Asker, _: Target, id: ObjectId) -> bool {
    q.chars(id).colors.has(q.words(asker.source).color(Color::Black)) && q.controller(id) == asker.controller
}
/// "Other creatures", than the one the spell chose.
fn all_but_the_chosen(q: &dyn Query, asker: &Asker, _: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature) && q.state().chosen_object(q.linked_to(asker)) != Some(id)
}
const ONLY_BLACK_MAY_BLOCK: u8 = 0;
const CANT_BLOCK_BUT_THE_CHOSEN: u8 = 1;

static KEPT_RULES: CardDef = CardDef {
    name: "Lasting Rule Test Kept Rules",
    types: TypeSet::of(&[CardType::Sorcery]),
    lasting_rules: &[
        LastingRule {
            text: "Black creatures you control can't be blocked this turn except by black creatures.",
            rule: LastingRuleKind::CantBeBlockedExceptByColors(ColorSet::of(Color::Black)),
            applies: black_of_yours,
        },
        LastingRule { text: "Other creatures can't block this turn.", rule: LastingRuleKind::CantBlock, applies: all_but_the_chosen },
    ],
    ..CardDef::BLANK
};

fn game() -> Game {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&RULES, &FILLER, &BEAR, &FLYER, &BLACK, &RED, &BLACK_RED, &KEPT_RULES])));
    let deck = vec![table.id_of(&FILLER); 30];
    let mut g = Game::new(table, &Setup { decks: vec![deck.clone(), deck], ..Default::default() });
    g.verify = true;
    g
}

fn permanent(g: &mut Game, def: &'static CardDef, controller: PlayerId) -> ObjectId {
    let id = g.state.push_obj(Obj::new(g.cards.id_of(def), controller, Zone::BATTLEFIELD));
    g.state.zone_push(Zone::BATTLEFIELD, id);
    id
}

/// The `index`th rule of `RULES` from P0's spell, which is gone to the graveyard already: its source has left (CR 611.2a).
fn rule(g: &mut Game, index: u8, about: Target, duration: Duration) {
    rule_with_value(g, index, about, 0, duration);
}

/// `rule` with the number its words fixed (`Game::add_lasting_rule_with_value`).
fn rule_with_value(g: &mut Game, index: u8, about: Target, value: u32, duration: Duration) {
    let spell = g.state.push_obj(Obj::new(g.cards.id_of(&RULES), P0, Zone::graveyard(P0)));
    g.state.zone_push(Zone::graveyard(P0), spell);
    let timestamp = g.state.timestamp();
    let kind = EffectKind::LastingRule { card: g.cards.id_of(&RULES), index, about, value };
    g.state.effect_push(ContinuousEffect { source: spell, controller: P0, timestamp, affected: spell, kind, duration, words: Words::NONE });
}

fn effect(g: &mut Game, on: ObjectId, kind: EffectKind, duration: Duration) {
    let timestamp = g.state.timestamp();
    g.state.effect_push(ContinuousEffect { source: on, controller: P1, timestamp, affected: on, kind, duration, words: Words::NONE });
}

/// Plays turn 1 (P0's) to its declaration of attackers, which `attack` answers, and returns that question and the next
/// declaration of blockers, if P1 is asked one.
fn combat(g: &mut Game, attack: impl Fn(&Request) -> Vec<(ObjectId, Target)>) -> (Request, Option<Request>) {
    let mut attackers = None;
    for _ in 0..200 {
        g.run();
        let request = g.pending().cloned().expect("a question");
        if attackers.is_some() && (matches!(request.kind, RequestKind::DeclareBlockers { .. }) || g.state.turn.step() > Step::DeclareBlockers) {
            let blocks = matches!(request.kind, RequestKind::DeclareBlockers { .. }).then_some(request);
            return (attackers.unwrap(), blocks);
        }
        let answer = match &request.kind {
            RequestKind::Priority { .. } => Answer::Pass,
            RequestKind::DeclareAttackers { .. } => {
                attackers = Some(request.clone());
                Answer::Attack(attack(&request))
            }
            other => panic!("unexpected question {other:?}"),
        };
        g.answer(request.id, request.player, answer).unwrap();
    }
    panic!("no combat");
}

/// Falter: a creature without flying that arrives after the rule began can't block either; a flyer can; and a creature
/// that loses its abilities is still under it, the rule being no ability of its.
#[test]
fn a_rule_about_creatures_without_flying_reaches_one_that_arrives_later() {
    let mut g = game();
    let attacker = permanent(&mut g, &BEAR, P0);
    let early = permanent(&mut g, &BEAR, P1);
    rule(&mut g, CANT_BLOCK, Target::None, Duration::EndOfTurn);
    let late = permanent(&mut g, &BEAR, P1);
    let flyer = permanent(&mut g, &FLYER, P1);
    effect(&mut g, early, EffectKind::LoseAllAbilities, Duration::EndOfTurn);
    let (_, blocks) = combat(&mut g, |_| vec![(attacker, Target::Player(P1))]);
    let RequestKind::DeclareBlockers { eligible, .. } = blocks.expect("the flyer may block").kind else { unreachable!() };
    assert_eq!(eligible, vec![flyer], "{early:?} and {late:?} can't block");
}

/// The same rule, ended: nothing is barred.
#[test]
fn a_rule_that_has_ended_bars_nothing() {
    let mut g = game();
    let attacker = permanent(&mut g, &BEAR, P0);
    let bear = permanent(&mut g, &BEAR, P1);
    rule(&mut g, CANT_BLOCK, Target::None, Duration::EndOfTurn);
    g.state.effects_retain(|e| !matches!(e.kind, EffectKind::LastingRule { .. }));
    let (_, blocks) = combat(&mut g, |_| vec![(attacker, Target::Player(P1))]);
    let RequestKind::DeclareBlockers { eligible, .. } = blocks.expect("asked").kind else { unreachable!() };
    assert_eq!(eligible, vec![bear]);
}

/// "Creatures can't be blocked this turn" of a set (Veiling Oddity): an attacker that arrived after the rule began, or that has
/// lost its abilities, can't be blocked; one the set leaves out, or any once the rule has ended, can.
#[test]
fn a_rule_that_creatures_cant_be_blocked_reaches_one_that_arrives_later_and_none_outside_its_set() {
    let set_up = |ended: bool| {
        let mut g = game();
        let early = permanent(&mut g, &BEAR, P0);
        rule(&mut g, CANT_BE_BLOCKED, Target::None, Duration::EndOfTurn);
        let late = permanent(&mut g, &BEAR, P0);
        let flyer = permanent(&mut g, &FLYER, P0);
        let blocker = permanent(&mut g, &FLYER, P1);
        effect(&mut g, early, EffectKind::LoseAllAbilities, Duration::EndOfTurn);
        if ended {
            g.state.effects_retain(|e| !matches!(e.kind, EffectKind::LastingRule { .. }));
        }
        let (_, blocks) = combat(&mut g, |_| [early, late, flyer].map(|id| (id, Target::Player(P1))).to_vec());
        let RequestKind::DeclareBlockers { allowed, .. } = blocks.expect("asked").kind else { unreachable!() };
        (allowed.iter().map(|&(by, attacker)| { assert_eq!(by, blocker); attacker }).collect::<Vec<_>>(), [early, late, flyer])
    };
    let (attackers, [_, _, flyer]) = set_up(false);
    assert_eq!(attackers, vec![flyer]);
    let (attackers, all) = set_up(true);
    assert_eq!(attackers, all.to_vec());
}

/// The `index`th rule of `KEPT_RULES`, the effect a spell of it makes: `RULES`' own, of the other card.
fn kept_rule(g: &mut Game, index: u8) -> EffectKind {
    rule(g, index, Target::None, Duration::EndOfTurn);
    let mut kind = g.state.effects.iter().max_by_key(|e| e.timestamp).expect("just made").kind;
    g.state.effects_retain(|e| e.kind != kind);
    if let EffectKind::LastingRule { card, .. } = &mut kind {
        *card = g.cards.id_of(&KEPT_RULES);
    }
    kind
}

/// A `KEPT_RULES` of P0's in `zone`.
fn spell_in(g: &mut Game, zone: Zone) -> ObjectId {
    let spell = g.state.push_obj(Obj::new(g.cards.id_of(&KEPT_RULES), P0, zone));
    g.state.zone_push(zone, spell);
    spell
}

/// "Can't be blocked except by black creatures" of a set (Dread Charge): only a blocker of the color, one of several colors among
/// them, may block an attacker in the set, whenever that attacker arrived; one outside the set anyone may block, and so
/// anything once the rule has ended.
#[test]
fn a_rule_that_only_a_color_may_block_reaches_one_that_arrives_later_and_none_outside_its_set() {
    for ended in [false, true] {
        let mut g = game();
        let early = permanent(&mut g, &BLACK, P0);
        let (spell, kind) = (spell_in(&mut g, Zone::graveyard(P0)), kept_rule(&mut g, ONLY_BLACK_MAY_BLOCK));
        let timestamp = g.state.timestamp();
        g.state.effect_push(ContinuousEffect { source: spell, controller: P0, timestamp, affected: spell, kind, duration: Duration::EndOfTurn, words: Words::NONE });
        let late = permanent(&mut g, &BLACK_RED, P0);
        let outside = permanent(&mut g, &RED, P0);
        let blockers = [&BLACK, &BLACK_RED, &RED, &BEAR].map(|def| permanent(&mut g, def, P1));
        effect(&mut g, early, EffectKind::LoseAllAbilities, Duration::EndOfTurn);
        if ended {
            g.state.effects_retain(|e| !matches!(e.kind, EffectKind::LastingRule { .. }));
        }
        let (_, blocks) = combat(&mut g, |_| [early, late, outside].map(|id| (id, Target::Player(P1))).to_vec());
        let RequestKind::DeclareBlockers { allowed, .. } = blocks.expect("asked").kind else { unreachable!() };
        let who = |attacker: ObjectId| blockers.into_iter().filter(|&by| allowed.contains(&(by, attacker))).collect::<Vec<_>>();
        let black = if ended { blockers.to_vec() } else { blockers[..2].to_vec() };
        assert_eq!([who(early), who(late), who(outside)], [black.clone(), black, blockers.to_vec()]);
    }
}

/// Both color words are read in the words the spell had as it made the rule (CR 612.1): changed to red, it takes in red
/// attackers, which only red creatures may block.
#[test]
fn a_rule_that_only_a_color_may_block_keeps_the_words_it_was_made_with() {
    let mut g = game();
    let (black, red) = (permanent(&mut g, &BLACK, P0), permanent(&mut g, &RED, P0));
    let (by_black, by_red) = (permanent(&mut g, &BLACK, P1), permanent(&mut g, &RED, P1));
    let (source, kind) = (permanent(&mut g, &KEPT_RULES, P0), kept_rule(&mut g, ONLY_BLACK_MAY_BLOCK));
    {
        let mut cx = Cx { g: &mut g, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        let change = |cx: &mut Cx, from, to| {
            let kind = EffectKind::ChangeText { from: Word::Color(from), to: Word::Color(to) };
            cantrip_api::Game::add_effect(cx, source, source, kind, Duration::Indefinite);
        };
        change(&mut cx, Color::Black, Color::Red);
        cantrip_api::Game::add_player_effect(&mut cx, P0, source, kind, Duration::EndOfTurn);
        change(&mut cx, Color::Red, Color::Green);
    }
    let (_, blocks) = combat(&mut g, |_| [black, red].map(|id| (id, Target::Player(P1))).to_vec());
    let RequestKind::DeclareBlockers { allowed, .. } = blocks.expect("asked").kind else { unreachable!() };
    let mut allowed = allowed.to_vec();
    allowed.sort_unstable();
    assert_eq!(allowed, vec![(by_black, black), (by_red, black), (by_red, red)]);
}

/// What a resolving spell chooses (Goblin War Cry's creature) it keeps for the rule it makes, after its card has left the stack
/// (CR 611.2a, 611.2c); a card in a graveyard keeps nothing.
#[test]
fn a_spell_keeps_what_it_chose_for_the_rule_it_makes() {
    for zone in [Zone::STACK, Zone::graveyard(P0)] {
        let mut g = game();
        let attacker = permanent(&mut g, &BEAR, P0);
        let (chosen, other) = (permanent(&mut g, &BEAR, P1), permanent(&mut g, &BEAR, P1));
        let (spell, kind) = (spell_in(&mut g, zone), kept_rule(&mut g, CANT_BLOCK_BUT_THE_CHOSEN));
        {
            let mut cx = Cx { g: &mut g, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
            let by = Query::text_linked(&cx, spell);
            cantrip_api::Game::remember_chosen_object(&mut cx, by, chosen);
            cantrip_api::Game::add_player_effect(&mut cx, P0, spell, kind, Duration::EndOfTurn);
            if zone == Zone::STACK {
                cantrip_api::Game::move_to(&mut cx, spell, Zone::graveyard(P0));
            }
        }
        let (_, blocks) = combat(&mut g, |_| vec![(attacker, Target::Player(P1))]);
        let eligible = blocks.map(|b| if let RequestKind::DeclareBlockers { eligible, .. } = b.kind { eligible } else { unreachable!() });
        assert_eq!(eligible, (zone == Zone::STACK).then(|| vec![chosen]), "{other:?} can't block");
    }
}

/// Goblin Diplomats: each creature that arrives later, and one that has lost its abilities, must attack - one requirement
/// for each, an effect and no ability; two such rules are two requirements each.
#[test]
fn each_creature_attacks_if_able_whenever_it_arrived() {
    let mut g = game();
    let early = permanent(&mut g, &BEAR, P0);
    rule(&mut g, MUST_ATTACK, Target::None, Duration::EndOfTurn);
    rule(&mut g, MUST_ATTACK, Target::None, Duration::EndOfTurn);
    let late = permanent(&mut g, &BEAR, P0);
    effect(&mut g, early, EffectKind::LoseAllAbilities, Duration::EndOfTurn);
    let (attackers, _) = combat(&mut g, |r| {
        let RequestKind::DeclareAttackers { requirements, .. } = &r.kind else { unreachable!() };
        requirements.suggested.clone()
    });
    let RequestKind::DeclareAttackers { requirements, .. } = &attackers.kind else { unreachable!() };
    let required: Vec<ObjectId> = requirements.required.iter().map(|r| r.attacker).collect();
    assert_eq!(required, vec![early, early, late, late]);
    assert_eq!(requirements.most, 4);
}

fn untap_step_of(g: &mut Game, player: PlayerId) {
    g.state.update_turn(|t| {
        t.active = player;
        t.set_step(Step::Untap);
    });
    let mut cx = Cx { g, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
    untap_step(&mut cx, player).expect("nothing is asked");
}

fn tapped(g: &mut Game, def: &'static CardDef, controller: PlayerId) -> ObjectId {
    let id = permanent(g, def, controller);
    g.state.update_obj(id, |o| o.tapped = true);
    id
}

fn lasting(g: &Game) -> usize {
    g.state.effects.iter().filter(|e| matches!(e.kind, EffectKind::LastingRule { .. } | EffectKind::DoesntUntap)).count()
}

/// Exhaustion's "creatures and lands target opponent controls don't untap during their next untap step": P0's untap step
/// is not P1's and neither untaps P1's permanents nor ends the rule; P1's next untap step leaves their creature that
/// arrived after it, and their land, tapped, and ends it; the one after untaps them.
#[test]
fn a_rule_about_untapping_holds_in_that_players_next_untap_step_and_ends_with_it() {
    let mut g = game();
    rule(&mut g, DOESNT_UNTAP, Target::Player(P1), Duration::DuringNextUntapStepOf(P1));
    let bear = tapped(&mut g, &BEAR, P1);
    let land = tapped(&mut g, &FILLER, P1);
    let mine = tapped(&mut g, &BEAR, P0);
    untap_step_of(&mut g, P0);
    assert!(!g.state.obj(mine).tapped, "P0's own creature is outside the set");
    assert_eq!(lasting(&g), 1, "P0's untap step is not P1's");
    effect(&mut g, bear, EffectKind::LoseAllAbilities, Duration::Indefinite);
    untap_step_of(&mut g, P1);
    assert!(g.state.obj(bear).tapped && g.state.obj(land).tapped);
    assert_eq!(lasting(&g), 0, "it ends with that untap step");
    untap_step_of(&mut g, P1);
    assert!(!g.state.obj(bear).tapped && !g.state.obj(land).tapped);
}

/// Tangle's "doesn't untap during its controller's next untap step", on P1's creature that P0 then takes: P1's untap step
/// is no longer its controller's and untaps nothing of P0's; P0's next is, leaving it tapped and ending the effect (the
/// Tamiyo, the Moon Sage ruling); P0's one after untaps it.
#[test]
fn doesnt_untap_during_its_controllers_next_untap_step_follows_a_change_of_control() {
    let mut g = game();
    let bear = tapped(&mut g, &BEAR, P1);
    let other = tapped(&mut g, &BEAR, P0);
    effect(&mut g, bear, EffectKind::DoesntUntap, Duration::DuringItsControllersNextUntapStep);
    {
        let mut cx = Cx { g: &mut g, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
        cantrip_api::Game::add_effect(&mut cx, bear, bear, EffectKind::Control(P0), Duration::Indefinite);
    }
    assert_eq!(g.state.obj(bear).controller, P0);
    untap_step_of(&mut g, P1);
    assert_eq!(lasting(&g), 1, "P1 no longer controls it");
    untap_step_of(&mut g, P0);
    assert!(g.state.obj(bear).tapped, "its new controller's next untap step");
    assert!(!g.state.obj(other).tapped);
    assert_eq!(lasting(&g), 0);
    untap_step_of(&mut g, P0);
    assert!(!g.state.obj(bear).tapped);
}

/// Sleep's "don't untap during that player's next untap step", on P1's creature that P0 then takes: P0's untap step is not
/// that player's, so it untaps; the effect waits for P1's.
#[test]
fn doesnt_untap_during_a_players_next_untap_step_holds_in_that_players_alone() {
    let mut g = game();
    let bear = tapped(&mut g, &BEAR, P0);
    effect(&mut g, bear, EffectKind::DoesntUntap, Duration::DuringNextUntapStepOf(P1));
    untap_step_of(&mut g, P0);
    assert!(!g.state.obj(bear).tapped);
    assert_eq!(lasting(&g), 1);
    untap_step_of(&mut g, P1);
    assert_eq!(lasting(&g), 0);
}

/// CR 107.3m, 608.2h, 611.2c: a rule whose words fixed an X keeps the number, each such effect its own, and asks each creature
/// as the rule is read.
#[test]
fn a_rule_about_an_open_set_keeps_the_x_its_words_fixed() {
    for (values, barred) in [(&[2][..], true), (&[3], false), (&[3, 2], true), (&[0, 1], false)] {
        let mut g = game();
        let bear = permanent(&mut g, &BEAR, P1);
        for &value in values {
            rule_with_value(&mut g, POWER_X_CANT_BLOCK, Target::None, value, Duration::EndOfTurn);
        }
        let taken_in = g.state.effects.iter().any(|e| g.lasting_rule_applies(e, bear));
        assert_eq!(taken_in, barred, "{values:?}");
    }
}

/// The id of a combat phase added to the turn, which has not begun (`Turn::phase_id`), and of the turn's own, which `combat` plays.
const ADDED: u32 = 7;
const THE_TURNS_OWN: u32 = 0;

fn eligible(attackers: &Request) -> Vec<ObjectId> {
    let RequestKind::DeclareAttackers { eligible, .. } = &attackers.kind else { unreachable!() };
    eligible.clone()
}

/// "Attacks that combat if able" (CR 508.1d, 611.2a; Illusionist's Gambit): required in the combat phase the rule is about, and in
/// no phase before it.
#[test]
fn a_requirement_about_an_added_combat_phase_waits_for_it() {
    for (phase, required) in [(ADDED, 0), (THE_TURNS_OWN, 1)] {
        let mut g = game();
        permanent(&mut g, &BEAR, P0);
        rule(&mut g, MUST_ATTACK, Target::None, Duration::DuringCombatPhase(phase));
        let (attackers, _) = combat(&mut g, |r| {
            let RequestKind::DeclareAttackers { requirements, .. } = &r.kind else { unreachable!() };
            requirements.suggested.clone()
        });
        let RequestKind::DeclareAttackers { requirements, .. } = &attackers.kind else { unreachable!() };
        assert_eq!(requirements.required.len(), required, "phase {phase}");
    }
}

/// "Only the chosen creatures can attack during that combat phase" (CR 508.1c; Last Night Together): what one spell named is one
/// restriction, so either of two may attack, and no other creature may, one that arrives later included. One of them gone, the
/// rest is as barred as before. Before that phase it says nothing. A second spell's words are a restriction beside it: only what
/// both name may attack.
#[test]
fn only_the_creatures_one_spell_named_can_attack_in_the_phase_it_is_about() {
    let named = |g: &mut Game, creatures: &[ObjectId], phase| {
        rule(g, ONLY_THE_NAMED, Target::Object(creatures[0]), Duration::DuringCombatPhase(phase));
        let first = *g.state.effects.iter().last().expect("the rule");
        for &creature in &creatures[1..] {
            let EffectKind::LastingRule { card, index, value, .. } = first.kind else { unreachable!() };
            g.state.effect_push(ContinuousEffect { kind: EffectKind::LastingRule { card, index, about: Target::Object(creature), value }, ..first });
        }
    };
    let can = |phase, second: bool, one_leaves: bool| {
        let mut g = game();
        let [a, b, c] = [(); 3].map(|()| permanent(&mut g, &BEAR, P0));
        named(&mut g, &[a, b], phase);
        if second {
            named(&mut g, &[b, c], phase);
        }
        let late = permanent(&mut g, &BEAR, P0);
        if one_leaves {
            let mut cx = Cx { g: &mut g, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
            cantrip_api::Game::exile_all(&mut cx, &[a]);
        }
        let (attackers, _) = combat(&mut g, |_| Vec::new());
        let all = [a, b, c, late];
        eligible(&attackers).iter().map(|id| all.iter().position(|x| x == id).expect("a Bear")).collect::<Vec<_>>()
    };
    assert_eq!(can(THE_TURNS_OWN, false, false), [0, 1]);
    assert_eq!(can(THE_TURNS_OWN, false, true), [1]);
    assert_eq!(can(THE_TURNS_OWN, true, false), [1]);
    assert_eq!(can(ADDED, false, false), [0, 1, 2, 3]);
}
