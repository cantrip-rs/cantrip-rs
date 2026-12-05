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
static FILLER: CardDef = CardDef { name: "Uncounterable Test Filler", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

fn table() -> &'static CardTable {
    Box::leak(Box::new(CardTable::new([&VEIL, &DETERMINED, &GAIN, &COUNTER, &FILLER])))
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
    let kind = EffectKind::LastingRule { card: g.cards.id_of(&DETERMINED), index: 0, about: Target::None };
    g.state.effect_push(ContinuousEffect { source: determined, controller: P0, timestamp, affected: determined, kind, duration: Duration::EndOfTurn, words: Words::NONE });
    let mut cx = cx(&mut g);
    let at = |cx: &Cx, id: ObjectId| cx.s().stack.iter().position(|i| i.object == id).unwrap();
    let items = [(determined, at(&cx, determined)), (gain, at(&cx, gain)), (theirs, at(&cx, theirs))];
    assert_eq!(crate::resolve::counter_items(&mut cx, &items), 2, "its source and the opponent's spell are countered");
    assert_eq!(cx.s().stack.iter().map(|i| i.object).collect::<Vec<_>>(), vec![gain], "the other spell P0 controls stays");
}

/// A rule about spells is shown on the spells it takes in and on nothing else (`Game::lasting_rule_applies`): not on a card
/// in its controller's hand, though its set's words ("spells you control") say nothing of where the object is.
#[test]
fn a_rule_about_spells_takes_in_only_spells() {
    let mut g = game([&[&GAIN], &[]]);
    let spell = on_stack(&mut g, &GAIN, P0);
    let timestamp = g.state.timestamp();
    let kind = EffectKind::LastingRule { card: g.cards.id_of(&VEIL), index: 0, about: Target::None };
    g.state.effect_push(ContinuousEffect { source: spell, controller: P0, timestamp, affected: spell, kind, duration: Duration::EndOfTurn, words: Words::NONE });
    let effect = *g.state.effects.last().unwrap();
    let in_hand = g.state.zone(Zone::hand(P0))[0];
    assert!(g.lasting_rule_applies(&effect, spell));
    assert!(!g.lasting_rule_applies(&effect, in_hand));
}
