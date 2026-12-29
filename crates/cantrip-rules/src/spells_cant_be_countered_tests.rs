//! "Spells you control can't be countered this turn" (CR 101.2, 701.6a, 611.2c; `LastingRuleKind::CantBeCountered`): a rule a
//! resolved spell gives an open set of spells, asked as a spell would be countered - so it takes in a spell already on the stack
//! as the effect began and one cast later that turn alike, and none of the opponent's, and ends with the turn. The counterspell
//! still resolves (the Veil of Summer and Determined rulings). Determined's "other spells you control" leaves out its source.
//! Over test cards shaped like Veil of Summer, Determined and Counterspell, played through the game's own priority.

use crate::{Cx, Game, Setup};
use cantrip_api::*;
use cantrip_mechanics::{effects, targets};

const P0: PlayerId = PlayerId(0);
const P1: PlayerId = PlayerId(1);

/// "Spells you control."
fn spells_you_control(q: &dyn Query, asker: &Asker, _: Target, id: ObjectId) -> bool {
    q.obj(id).controller == asker.controller
}
/// "Other spells you control."
fn other_spells_you_control(q: &dyn Query, asker: &Asker, about: Target, id: ObjectId) -> bool {
    id != asker.source && spells_you_control(q, asker, about, id)
}

fn veil(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_lasting_rule(item, 0, Target::None, Duration::EndOfTurn);
    Ok(())
}
fn gain_one(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    g.gain_life(item.controller, 1);
    Ok(())
}
/// "Draw a card" after the counter: what the counterspell does besides countering still happens (the rulings).
fn counter_then_draw(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counter_first_target(g, item)?;
    g.draw(item.controller, 1);
    Ok(())
}

const fn instant(name: &'static str, targets: &'static [TargetSpec], effect: Effect) -> CardDef {
    CardDef { name, types: TypeSet::of(&[CardType::Instant]), spell: spell(targets, effect), ..CardDef::BLANK }
}
static VEIL: CardDef = CardDef {
    lasting_rules: &[LastingRule { text: "Spells you control can't be countered this turn.", rule: LastingRuleKind::CantBeCountered, applies: spells_you_control }],
    ..instant("Uncounterable Test Veil", &[], veil)
};
static DETERMINED: CardDef = CardDef {
    lasting_rules: &[LastingRule {
        text: "Other spells you control can't be countered this turn.",
        rule: LastingRuleKind::CantBeCountered,
        applies: other_spells_you_control,
    }],
    ..instant("Uncounterable Test Determined", &[], veil)
};
static GAIN: CardDef = instant("Uncounterable Test Gain", &[], gain_one);
static COUNTER: CardDef = instant("Uncounterable Test Counter", &[targets::SPELL], counter_then_draw);
static RED_COUNTER: CardDef = CardDef { colors: Some(ColorSet::of(Color::Red)), ..instant("Uncounterable Test Red Counter", &[targets::SPELL], counter_then_draw) };
/// "Spells you control can't be countered by red or black spells this turn" (Autumn's Veil's shape).
static COLORED_VEIL: CardDef = CardDef {
    lasting_rules: &[LastingRule {
        text: "Spells you control can't be countered by red or black spells this turn.",
        rule: LastingRuleKind::CantBeCounteredBySpellsOf(ColorSet::of(Color::Red).with(Color::Black)),
        applies: spells_you_control,
    }],
    ..instant("Uncounterable Test Colored Veil", &[], veil)
};
static FILLER: CardDef = CardDef { name: "Uncounterable Test Filler", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };
/// "This spell can't be countered" (Abrupt Decay's shape).
static PRINTED: CardDef = CardDef { keywords: Keywords::of(&[Keyword::CantBeCountered]), ..instant("Uncounterable Test Printed", &[], gain_one) };
/// "If you have no cards in hand, this spell can't be countered" (Demonfire's shape).
static HELLBENT: CardDef = CardDef { uncounterable_if: &[cantrip_mechanics::you_have_no_cards_in_hand], ..instant("Uncounterable Test Hellbent", &[], gain_one) };
/// "Spells and abilities you control can't be countered" for abilities (Spider-Punk's shape): every ability.
fn every_ability(_: &dyn Query, _: &Asker, _: &StackItem) -> bool {
    true
}
static SHIELD: CardDef = CardDef {
    name: "Uncounterable Test Shield",
    has_cost: false,
    types: TypeSet::of(&[CardType::Artifact]),
    uncounterable_abilities: &[every_ability],
    ..CardDef::BLANK
};

fn table() -> &'static CardTable {
    Box::leak(Box::new(CardTable::new([&VEIL, &DETERMINED, &GAIN, &COUNTER, &FILLER, &PRINTED, &HELLBENT, &SHIELD, &RED_COUNTER, &COLORED_VEIL])))
}

/// A game of two, each deck starting with `spells` (P0's, then P1's), which are in the opening hands.
fn game(spells: [&[&'static CardDef]; 2]) -> Game {
    let table = table();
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

/// `player` casts `spell` from their hand at their next priority in a main phase of turn `turn`, with `targets`; it is left
/// on the stack. The spell.
fn cast(g: &mut Game, turn: u32, player: PlayerId, spell: &'static CardDef, targets: &[Target]) -> ObjectId {
    let card = g.cards.id_of(spell);
    let ask = until(g, |g, r| {
        r.player == player && g.state.turn.number == turn && g.state.turn.step() == Step::PrecombatMain && matches!(r.kind, RequestKind::Priority { .. })
    });
    let RequestKind::Priority { options } = &ask.kind else { unreachable!() };
    let option = options
        .iter()
        .find(|o| o.kind == ActionKind::CastSpell && o.source.is_some_and(|s| g.state.obj(s).card == card))
        .expect("the spell is offered");
    let mut action = Action::of(option);
    action.targets = targets.to_vec();
    g.answer(ask.id, player, Answer::Act(action)).unwrap();
    g.state.stack.last().expect("the spell is on the stack").object
}

/// Passes until the stack is empty.
fn resolve_all(g: &mut Game) {
    until(g, |g, r| g.state.stack.is_empty() && matches!(r.kind, RequestKind::Priority { .. }));
}

/// Passes until the top item of the stack has resolved.
fn resolve_top(g: &mut Game) {
    let below = g.state.stack.len() - 1;
    until(g, |g, r| g.state.stack.len() == below && matches!(r.kind, RequestKind::Priority { .. }));
}

fn countered(g: &Game, spell: ObjectId) -> bool {
    g.log.iter().any(|r| matches!(r.event, Event::Countered { spell: s } if s == spell))
}

fn hand_size(g: &Game, player: PlayerId) -> usize {
    g.state.zone(Zone::hand(player)).len()
}

/// A spell already on the stack as the effect begins can't be countered: the counterspell resolves, does the rest of what it
/// says, and the spell then resolves.
#[test]
fn a_spell_on_the_stack_as_the_effect_begins_cant_be_countered() {
    let mut g = game([&[&GAIN, &VEIL], &[&COUNTER]]);
    let gain = cast(&mut g, 1, P0, &GAIN, &[]);
    cast(&mut g, 1, P0, &VEIL, &[]);
    resolve_top(&mut g);
    cast_at_priority(&mut g, P1, &COUNTER, &[Target::Object(gain)]);
    let hand = hand_size(&g, P1);
    resolve_top(&mut g);
    assert!(!countered(&g, gain), "the spell is not countered");
    assert!(g.state.stack.iter().any(|i| i.object == gain), "the spell is still on the stack");
    assert_eq!(hand_size(&g, P1), hand + 1, "the counterspell still draws");
    resolve_all(&mut g);
    assert_eq!(g.state.player(P0).life, 21, "the spell resolved");
}

/// A spell cast after the effect began that turn can't be countered either: the rule is asked as the counter would happen.
#[test]
fn a_spell_cast_later_that_turn_cant_be_countered() {
    let mut g = game([&[&VEIL, &GAIN], &[&COUNTER]]);
    cast(&mut g, 1, P0, &VEIL, &[]);
    resolve_all(&mut g);
    let gain = cast(&mut g, 1, P0, &GAIN, &[]);
    cast_at_priority(&mut g, P1, &COUNTER, &[Target::Object(gain)]);
    resolve_all(&mut g);
    assert!(!countered(&g, gain));
    assert_eq!(g.state.player(P0).life, 21);
}

/// The opponent's spells are not "spells you control": P1's spell is countered by P0's counterspell.
#[test]
fn an_opponents_spell_can_be_countered() {
    let mut g = game([&[&VEIL, &COUNTER], &[&GAIN]]);
    cast(&mut g, 1, P0, &VEIL, &[]);
    resolve_all(&mut g);
    // P0 passes with the stack empty; P1 casts and P0 answers it.
    let gain = cast_at_priority(&mut g, P1, &GAIN, &[]);
    cast_at_priority(&mut g, P0, &COUNTER, &[Target::Object(gain)]);
    resolve_all(&mut g);
    assert!(countered(&g, gain));
    assert_eq!(g.state.player(P1).life, 20);
}

/// "This turn": the effect ends with the turn, and P0's spell on P1's turn is countered.
#[test]
fn the_effect_ends_with_the_turn() {
    let mut g = game([&[&VEIL, &GAIN], &[&COUNTER]]);
    cast(&mut g, 1, P0, &VEIL, &[]);
    resolve_all(&mut g);
    assert!(g.state.effects.iter().any(|e| matches!(e.kind, EffectKind::LastingRule { .. })));
    until(&mut g, |g, r| g.state.turn.number == 2 && g.state.turn.step() == Step::PrecombatMain && r.player == P0 && matches!(r.kind, RequestKind::Priority { .. }));
    assert!(!g.state.effects.iter().any(|e| matches!(e.kind, EffectKind::LastingRule { .. })), "the rule ended with turn 1");
    let gain = cast_at_priority(&mut g, P0, &GAIN, &[]);
    cast_at_priority(&mut g, P1, &COUNTER, &[Target::Object(gain)]);
    resolve_all(&mut g);
    assert!(countered(&g, gain));
    assert_eq!(g.state.player(P0).life, 20);
}

/// `player` casts `spell` at their next priority, whatever the step, with `targets`; it is left on the stack.
fn cast_at_priority(g: &mut Game, player: PlayerId, spell: &'static CardDef, targets: &[Target]) -> ObjectId {
    let card = g.cards.id_of(spell);
    let ask = until(g, |_, r| r.player == player && matches!(r.kind, RequestKind::Priority { .. }));
    let RequestKind::Priority { options } = &ask.kind else { unreachable!() };
    let option = options
        .iter()
        .find(|o| o.kind == ActionKind::CastSpell && o.source.is_some_and(|s| g.state.obj(s).card == card))
        .expect("the spell is offered");
    let mut action = Action::of(option);
    action.targets = targets.to_vec();
    g.answer(ask.id, player, Answer::Act(action)).unwrap();
    g.state.stack.last().expect("the spell is on the stack").object
}

fn cx(game: &mut Game) -> Cx<'_> {
    Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

/// A spell of `def` on the stack, controlled by `controller`.
fn on_stack(g: &mut Game, def: &'static CardDef, controller: PlayerId) -> ObjectId {
    let card = g.cards.id_of(def);
    let id = g.state.push_obj(Obj::new(card, controller, Zone::STACK));
    g.state.zone_push(Zone::STACK, id);
    g.state.stack_push(crate::actions::stack_item(StackKind::Spell, id, AbilityRef { card, index: 0 }, controller, &[]));
    id
}

/// Determined's "other spells you control" leaves out its source, the one spell its words name otherwise: of the two spells
/// one instruction counters, its source is countered and the other spell of its controller's stays.
#[test]
fn other_spells_leaves_out_the_source() {
    let mut g = game([&[], &[]]);
    let determined = on_stack(&mut g, &DETERMINED, P0);
    let gain = on_stack(&mut g, &GAIN, P0);
    let theirs = on_stack(&mut g, &GAIN, P1);
    let timestamp = g.state.timestamp();
    let kind = EffectKind::LastingRule { card: g.cards.id_of(&DETERMINED), index: 0, about: Target::None, value: 0 };
    g.state.effect_push(ContinuousEffect { source: determined, controller: P0, timestamp, affected: determined, kind, duration: Duration::EndOfTurn, words: Words::NONE });
    let mut cx = cx(&mut g);
    let at = |cx: &Cx, id: ObjectId| cx.s().stack.iter().position(|i| i.object == id).unwrap();
    let items = [(determined, at(&cx, determined)), (gain, at(&cx, gain)), (theirs, at(&cx, theirs))];
    assert_eq!(crate::resolve::counter_items(&mut cx, &items), 2, "its source and the opponent's spell are countered");
    assert_eq!(cx.s().stack.iter().map(|i| i.object).collect::<Vec<_>>(), vec![gain], "the other spell P0 controls stays");
}

/// "Can't be countered by red or black spells" (`LastingRuleKind::CantBeCounteredBySpellsOf`): what is resolving decides - a spell of
/// one of those colors as it is now, though it has left the stack as it resolves (CR 608.2h), and no ability of a red source, no
/// spell of another color, and nothing where no spell or ability is carrying out its instructions. What the counter then does,
/// and what a question says it would do, are the same answer.
#[test]
fn a_rule_about_the_colors_of_the_counterspell_stops_only_such_a_spell() {
    use cantrip_api::Game as _;
    use cantrip_state::{Frame, FrameKind};
    let mut g = game([&[], &[]]);
    let gain = on_stack(&mut g, &GAIN, P0);
    let theirs = on_stack(&mut g, &GAIN, P1);
    let timestamp = g.state.timestamp();
    let kind = EffectKind::LastingRule { card: g.cards.id_of(&COLORED_VEIL), index: 0, about: Target::None, value: 0 };
    g.state.effect_push(ContinuousEffect { source: gain, controller: P0, timestamp, affected: gain, kind, duration: Duration::EndOfTurn, words: Words::NONE });
    // Whether P0's spell and P1's would be countered by what resolves now, the item on the top of the stack.
    let would = |g: &mut Game| {
        let serial = g.state.stack.last().expect("something to resolve").serial;
        g.state.frame_push(Frame::new(FrameKind::Resolve { serial }));
        let frame = g.state.agenda.len() - 1;
        let cx = Cx { frame, ..cx(g) };
        [gain, theirs].map(|id| cx.can_be_countered(Target::Object(id)))
    };
    let red = on_stack(&mut g, &RED_COUNTER, P1);
    assert_eq!(would(&mut g), [false, true], "a red spell, and only P0's spells");
    cx(&mut g).add_effect(red, red, EffectKind::SetColors(ColorSet::of(Color::Green)), Duration::Indefinite);
    assert_eq!(would(&mut g), [true, true], "it is green as it resolves");
    cx(&mut g).add_effect(red, red, EffectKind::SetColors(ColorSet::of(Color::Black)), Duration::Indefinite);
    assert_eq!(would(&mut g), [false, true], "black");
    let serial = g.state.stack.last().unwrap().serial;
    cantrip_api::Game::exile(&mut cx(&mut g), red);
    assert!(g.state.stack.iter().all(|i| i.serial != serial), "it left the stack as it resolved");
    let frame = g.state.agenda.len() - 1;
    assert!(!Cx { frame, ..cx(&mut g) }.can_be_countered(Target::Object(gain)), "it was black as it last was");
    assert!(cx(&mut g).can_be_countered(Target::Object(gain)), "nothing resolving");

    on_stack(&mut g, &COUNTER, P1);
    assert_eq!(would(&mut g), [true, true], "a colorless spell");
    let card = g.cards.id_of(&RED_COUNTER);
    let source = g.state.push_obj(Obj::new(card, P1, Zone::BATTLEFIELD));
    g.state.zone_push(Zone::BATTLEFIELD, source);
    g.state.stack_push(crate::actions::stack_item(StackKind::Activated, source, AbilityRef { card, index: 0 }, P1, &[]));
    assert_eq!(would(&mut g), [true, true], "an ability of a red source is no spell");
}

/// What a "counter it unless [they pay]" question says declining does (`intrinsic::counter_unless_question`) is the engine's
/// answer as it is asked (`Game::can_be_countered`, CR 101.2, 118.12a): countered for a spell that can be; "can't be countered"
/// for one that can't by its own text, by its cast's mark (Mistrise Village) or by a resolved rule (Veil of Summer); its
/// ability's words for an ability, and "can't be countered" for one a static ability keeps from being countered (Spider-Punk);
/// nothing left to counter once it has left the stack.
#[test]
fn a_counter_unless_question_says_what_declining_does() {
    use cantrip_api::intrinsic::*;
    use cantrip_api::Game as _;
    let mut g = game([&[], &[]]);
    let plain = on_stack(&mut g, &GAIN, P1);
    let printed = on_stack(&mut g, &PRINTED, P1);
    let marked = on_stack(&mut g, &GAIN, P1);
    g.state.update_obj(marked, |o| o.marks.cant_be_countered = true);
    let veiled = on_stack(&mut g, &GAIN, P0);
    let timestamp = g.state.timestamp();
    let kind = EffectKind::LastingRule { card: g.cards.id_of(&VEIL), index: 0, about: Target::None, value: 0 };
    g.state.effect_push(ContinuousEffect { source: veiled, controller: P0, timestamp, affected: veiled, kind, duration: Duration::EndOfTurn, words: Words::NONE });
    let card = g.cards.id_of(&FILLER);
    let land = g.state.push_obj(Obj::new(card, P1, Zone::BATTLEFIELD));
    g.state.zone_push(Zone::BATTLEFIELD, land);
    g.state.stack_push(crate::actions::stack_item(StackKind::Activated, land, AbilityRef { card, index: 0 }, P1, &[]));
    let ability = g.state.stack.last().unwrap().serial;

    let mut cx = cx(&mut g);
    // The words the payment would ask with now (`Wording::words`); the payment's own question stays `COUNTERED_UNLESS_PAID`.
    let countered_unless_paid = |cx: &Cx, countered: Target| {
        let wording = cantrip_api::intrinsic::countered_unless_paid(countered);
        assert!(std::ptr::eq(wording.question, cantrip_api::intrinsic::countered_unless_paid(Target::None).question) && wording.question.ask == COUNTERED_UNLESS_PAID.ask);
        wording.words(cx)
    };
    let asked = |cx: &Cx, countered: Target| counter_unless_wording(countered, &cantrip_mechanics::COUNTERED_AND_EXILED_UNLESS_PAID).words(cx).ask;
    assert_eq!(countered_unless_paid(&cx, Target::Object(plain)).ask, "pay {cost}, or {subject} is countered?");
    assert_eq!(asked(&cx, Target::Object(plain)), "pay {cost}, or {subject} is countered and exiled?");
    assert_eq!(Declined::now(&cx, Target::Object(plain)), Declined::Countered);
    assert_eq!(Declined::now(&cx, Target::Ability(ability)), Declined::AbilityCountered);
    for uncounterable in [printed, marked, veiled] {
        assert!(!cx.can_be_countered(Target::Object(uncounterable)));
        assert_eq!(Declined::now(&cx, Target::Object(uncounterable)), Declined::CantBeCountered);
        assert_eq!(countered_unless_paid(&cx, Target::Object(uncounterable)).ask, "pay {cost}? {subject} can't be countered");
        assert_eq!(asked(&cx, Target::Object(uncounterable)), "pay {cost}? {subject} can't be countered", "nothing is exiled either");
    }
    assert_eq!(countered_unless_paid(&cx, Target::Ability(ability)).ask, "pay {cost}, or {subject}'s ability is countered?");

    let shield = cx.cards().id_of(&SHIELD);
    let id = cx.st().push_obj(Obj::new(shield, P1, Zone::BATTLEFIELD));
    cx.st().zone_push(Zone::BATTLEFIELD, id);
    assert!(!cx.can_be_countered(Target::Ability(ability)));
    assert_eq!(Declined::now(&cx, Target::Ability(ability)), Declined::AbilityCantBeCountered);
    assert_eq!(countered_unless_paid(&cx, Target::Ability(ability)).ask, "pay {cost}? {subject}'s ability can't be countered");

    crate::resolve::counter(&mut cx, plain);
    assert!(!cx.can_be_countered(Target::Object(plain)), "it has left the stack");
    assert_eq!(Declined::now(&cx, Target::Object(plain)), Declined::NothingLeft);
    assert_eq!(countered_unless_paid(&cx, Target::Object(plain)).ask, "pay {cost}? There is nothing left to counter");
    let at = cx.s().stack.iter().position(|i| i.serial == ability).unwrap();
    cx.st().stack_remove(at);
    assert_eq!(countered_unless_paid(&cx, Target::Ability(ability)).ask, "pay {cost}? There is nothing left to counter");
}

/// A rule about spells is shown on the spells it takes in and on nothing else (`Game::lasting_rule_applies`): not on a card
/// in its controller's hand, though its set's words ("spells you control") say nothing of where the object is.
#[test]
fn a_rule_about_spells_takes_in_only_spells() {
    let mut g = game([&[&GAIN], &[]]);
    let spell = on_stack(&mut g, &GAIN, P0);
    let timestamp = g.state.timestamp();
    let kind = EffectKind::LastingRule { card: g.cards.id_of(&VEIL), index: 0, about: Target::None, value: 0 };
    g.state.effect_push(ContinuousEffect { source: spell, controller: P0, timestamp, affected: spell, kind, duration: Duration::EndOfTurn, words: Words::NONE });
    let effect = *g.state.effects.last().unwrap();
    let in_hand = g.state.zone(Zone::hand(P0))[0];
    assert!(g.lasting_rule_applies(&effect, spell));
    assert!(!g.lasting_rule_applies(&effect, in_hand));
}

/// Exiles cards from `player`'s hand until `cards` are left.
fn hold(g: &mut Game, player: PlayerId, cards: usize) {
    while hand_size(g, player) > cards {
        let card = g.state.zone(Zone::hand(player))[0];
        cantrip_api::Game::exile(&mut cx(g), card);
    }
}

/// "If you have no cards in hand, this spell can't be countered" (Demonfire, `CardDef::uncounterable_if`) is asked as the counter
/// would happen, of the hand of the spell's controller alone, and of the spell that says it alone: the same spell on the stack can
/// be countered while its controller holds a card, can't once that hand is empty, whatever its opponent holds, and can again with
/// a card drawn since.
#[test]
fn a_condition_on_countering_is_asked_as_the_counter_would_happen() {
    use cantrip_api::Game as _;
    let mut g = game([&[], &[]]);
    let filler = g.cards.id_of(&FILLER);
    for player in [P0, P1] {
        let card = g.state.push_obj(Obj::new(filler, player, Zone::hand(player)));
        g.state.zone_push(Zone::hand(player), card);
        let card = g.state.push_obj(Obj::new(filler, player, Zone::library(player)));
        g.state.zone_push(Zone::library(player), card);
    }
    let spell = on_stack(&mut g, &HELLBENT, P0);
    let plain = on_stack(&mut g, &GAIN, P0);
    let can = |g: &mut Game, id: ObjectId| cx(g).can_be_countered(Target::Object(id));
    hold(&mut g, P0, 1);
    hold(&mut g, P1, 0);
    assert_eq!(hand_size(&g, P0), 1);
    assert!(can(&mut g, spell), "its controller has a card in hand");
    hold(&mut g, P0, 0);
    assert!(!can(&mut g, spell), "its controller has none");
    assert!(can(&mut g, plain), "another spell of theirs says nothing of the kind");
    cx(&mut g).draw(P1, 1);
    assert_eq!(hand_size(&g, P1), 1);
    assert!(!can(&mut g, spell), "the opponent's hand is not asked about");
    cx(&mut g).draw(P0, 1);
    assert!(can(&mut g, spell), "a card drawn since makes it counterable again");
    hold(&mut g, P0, 0);
    let items = [spell, plain].map(|id| (id, g.state.stack.iter().position(|i| i.object == id).unwrap()));
    assert_eq!(crate::resolve::counter_items(&mut cx(&mut g), &items), 1, "only the other spell is countered");
    assert!(g.state.stack.iter().any(|i| i.object == spell), "the spell is still on the stack");
}
