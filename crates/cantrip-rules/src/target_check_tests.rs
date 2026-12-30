//! A resolving spell or ability checks its targets once, as its resolution begins (CR 608.2b, `StackItem::target_check`), over
//! test cards whose first instruction changes the game: what it makes of a target doesn't keep the rest of the effect from it,
//! what was illegal then stays so, and a target that is no longer there (CR 400.7, 702.26b, 800.4a) is not acted on.
use crate::actions::stack_item;
use crate::{Game, Setup};
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

static BEAR: CardDef =
    CardDef { name: "Checked Bear", types: TypeSet::of(&[CardType::Creature]), power: Some(2), toughness: Some(5), ..CardDef::BLANK };
static SHROUDED: CardDef = CardDef { name: "Checked Shrouded Bear", keywords: Keywords::of(&[Keyword::Shroud]), ..BEAR };
static LAND: CardDef = CardDef { name: "Checked Land", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

fn creature(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if q.is_on_battlefield(id) && q.chars(id).is(CardType::Creature))
}

fn player(_: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Player(_))
}

/// "[Each target] gains shroud until end of turn."
fn shroud(g: &mut dyn cantrip_api::Game, item: &StackItem) {
    let targets = g.state().targets(item).to_vec();
    let _ = g.one_instruction(&mut |g| {
        for t in &targets {
            if let Target::Object(id) = *t {
                g.add_effect(item.object, id, EffectKind::AddKeywords(Keywords::of(&[Keyword::Shroud])), Duration::EndOfTurn);
            }
        }
        Ok(())
    });
    g.end_sentence();
}

/// "Put a +1/+1 counter on each target", those the spell may still act on.
fn counters(g: &mut dyn cantrip_api::Game, item: &StackItem) {
    for slot in 0..item.target_count as usize {
        if g.target_legal(item, slot)
            && let Target::Object(id) = g.state().target(item, slot)
        {
            g.add_counters(id, CounterKind::PlusOne, 1);
        }
    }
}

fn shroud_ask_counters(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    shroud(g, item);
    g.ask(item.controller, RequestKind::May { source: item.object, purpose: Purpose::Ask(&GO_ON) })?;
    assert!(g.state().stack.iter().all(|i| i.target_check == TargetCheck::NOT_MADE), "a copy of the item is judged anew");
    counters(g, item);
    Ok(())
}
const GO_ON: Question = Question::new("GoOn", "go on?", "", "Yes", "No");

/// The same in stages, the first of which is not run again.
fn staged(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    match g.stage() {
        0 => {
            shroud(g, item);
            Err(g.ask_then(1, item.controller, RequestKind::May { source: item.object, purpose: Purpose::Ask(&GO_ON) }))
        }
        _ => {
            counters(g, item);
            Ok(())
        }
    }
}

/// "All creatures lose shroud. Put a +1/+1 counter on each target."
fn unshroud_counters(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    let all = g.state().battlefield().to_vec();
    g.one_instruction(&mut |g| {
        for &id in &all {
            g.add_effect(item.object, id, EffectKind::LoseAllAbilities, Duration::EndOfTurn);
        }
        Ok(())
    })?;
    g.end_sentence();
    counters(g, item);
    Ok(())
}

/// "Target creature becomes a land. This deals 1 damage to it. Put a +1/+1 counter on it."
fn land_damage_counter(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(id) = item.target(0) else { return Ok(()) };
    let land = g.card_id(&LAND);
    let values = Copiable::of(land);
    g.become_copy(item.object, id, values, values, Duration::EndOfTurn);
    if g.target_legal(item, 0) {
        assert_eq!(g.damage(item.object, item.target(0), 1), 0, "a land is dealt no damage (CR 120.1a)");
    }
    counters(g, item);
    Ok(())
}

fn phase_counters(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(id) = item.target(0) {
        g.phase_out(&[id]);
    }
    assert!(!g.target_legal(item, 0) && g.target_legal(item, 1));
    counters(g, item);
    Ok(())
}

fn exile_counters(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(id) = item.target(0) {
        let exiled = g.exile(id);
        g.put_onto_battlefield(exiled, item.controller, false)?;
    }
    assert!(!g.target_legal(item, 0) && g.target_legal(item, 1));
    counters(g, item);
    Ok(())
}

/// "Exile this spell. [Each target] gains shroud until end of turn", its last instruction, with no event after it.
fn exile_itself_shroud(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    g.exile(item.object);
    let Target::Object(id) = item.target(0) else { return Ok(()) };
    g.add_effect(item.object, id, EffectKind::AddKeywords(Keywords::of(&[Keyword::Shroud])), Duration::EndOfTurn);
    Ok(())
}

/// "Target player gains hexproof until end of turn. They lose 1 life", with a question between.
fn hexproof_player(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(p) = item.target(0) else { return Ok(()) };
    g.add_player_effect(p, item.object, EffectKind::PlayerHexproof, Duration::EndOfTurn);
    g.ask(item.controller, RequestKind::May { source: item.object, purpose: Purpose::Ask(&GO_ON) })?;
    if g.target_legal(item, 0) {
        g.gain_life(item.controller, 7);
    }
    Ok(())
}

fn mode_shroud(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    shroud(g, item);
    unshroud_counters(g, item)
}

/// "All creatures lose all abilities. Distribute +1/+1 counters among the targets", each share as announced.
fn unshroud_shares(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    unshroud_counters(g, item)?;
    for slot in 0..item.target_count as usize {
        if g.target_legal(item, slot)
            && let Target::Object(id) = g.state().target(item, slot)
        {
            g.add_counters(id, CounterKind::PlusOne, 10 * g.state().share(item, slot) as i32);
        }
    }
    Ok(())
}

const CREATURES: &[TargetSpec] = &[up_to(TargetSpec::ANY_NUMBER, creature)];
const TWO: &[TargetSpec] = &[target(creature), target(creature)];

const fn sorcery(name: &'static str, targets: &'static [TargetSpec], effect: Effect) -> CardDef {
    CardDef { name, types: TypeSet::of(&[CardType::Sorcery]), spell: spell(targets, effect), ..CardDef::BLANK }
}

static ASKS: CardDef = sorcery("Checked Asks", CREATURES, shroud_ask_counters);
static STAGED: CardDef = sorcery("Checked Staged", CREATURES, staged);
static UNSHROUDS: CardDef = sorcery("Checked Unshrouds", CREATURES, unshroud_counters);
static LANDS: CardDef = sorcery("Checked Lands", &[target(creature)], land_damage_counter);
static PHASES: CardDef = sorcery("Checked Phases", TWO, phase_counters);
static EXILES: CardDef = sorcery("Checked Exiles", TWO, exile_counters);
static PROTECTS: CardDef = sorcery("Checked Protects", &[target(player)], hexproof_player);
static LEAVES: CardDef = sorcery("Checked Leaves", CREATURES, exile_itself_shroud);
/// Two modes, each "Two target creatures gain shroud. All creatures lose all abilities. Put a +1/+1 counter on each of those two."
static MODES: CardDef = CardDef {
    name: "Checked Modes",
    types: TypeSet::of(&[CardType::Sorcery]),
    spell: Some(SpellDef::MODAL),
    modal: Some(&modes(&[mode(mode_shroud, "First").targets(TWO), mode(mode_shroud, "Second").targets(TWO)]).choose(2, 2)),
    ..CardDef::BLANK
};

static LEFT: CardDef = sorcery("Checked Left", TWO, unshroud_shares);
static RIGHT: CardDef = sorcery("Checked Right", TWO, unshroud_shares);
static FUSED: CardDef = CardDef {
    name: "Checked Left // Checked Right",
    types: TypeSet::of(&[CardType::Sorcery]),
    split: Some((&LEFT, &RIGHT)),
    fuse: true,
    ..CardDef::BLANK
};

fn game(players: usize) -> Game {
    let table: &'static CardTable =
        Box::leak(Box::new(CardTable::new([&BEAR, &SHROUDED, &LAND, &ASKS, &STAGED, &UNSHROUDS, &LANDS, &PHASES, &EXILES, &PROTECTS, &MODES, &LEFT, &RIGHT, &FUSED, &LEAVES])));
    let mut g = Game::new(table, &Setup { decks: vec![vec![table.id_of(&LAND); 20]; players], ..Default::default() });
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    g.state.update_turn(|t| {
        t.number = 1;
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    g.state.frame_push(Frame::new(FrameKind::Priority));
    g.verify = true;
    g
}

fn put(g: &mut Game, def: &'static CardDef) -> ObjectId {
    let id = g.state.push_obj(Obj::new(g.cards.id_of(def), YOU, Zone::BATTLEFIELD));
    g.state.zone_push(Zone::BATTLEFIELD, id);
    g.state.see_statics();
    id
}

/// YOU's `spell` with `targets`, each for the spec beside it, resolving.
fn resolve(g: &mut Game, spell: &'static CardDef, targets: &[(Target, u8)]) {
    resolve_divided(g, spell, targets, &[]);
}

/// `resolve`, each target with its share of a divided total.
fn resolve_divided(g: &mut Game, spell: &'static CardDef, targets: &[(Target, u8)], shares: &[u32]) {
    let card = g.cards.id_of(spell);
    let id = g.state.push_obj(Obj::new(card, YOU, Zone::STACK));
    g.state.zone_push(Zone::STACK, id);
    let mut item = stack_item(StackKind::Spell, id, AbilityRef { card, index: 0 }, YOU, &[]);
    item.modes = if spell.modal.is_some() { 0b11 } else { 0 };
    item.way = if spell.fuse { cantrip_state::WAY_FUSED } else { 0 };
    let (chosen, of): (Vec<Target>, Vec<u8>) = targets.iter().copied().unzip();
    g.state.set_item_targets(&mut item, &chosen, &of, shares);
    g.state.stack_push(item);
    let serial = g.state.stack.last().unwrap().serial;
    g.state.frame_push(Frame::new(FrameKind::Resolve { serial }));
    g.run();
}

fn yes(g: &mut Game) {
    let r = g.pending().cloned().expect("a question");
    assert!(matches!(r.kind, RequestKind::May { .. }), "{:?}", r.kind);
    g.answer(r.id, r.player, Answer::Yes).unwrap();
}

fn counted(g: &Game, id: ObjectId) -> i32 {
    g.state.obj(id).counters(CounterKind::PlusOne)
}

fn at(id: ObjectId, spec: u8) -> (Target, u8) {
    (Target::Object(id), spec)
}

/// The resolution is run again from its start with the answer, or goes on in stages from what it did: either way the targets it
/// gave shroud were legal as it began.
#[test]
fn a_target_the_resolution_gives_shroud_is_still_acted_on() {
    for spell in [&ASKS, &STAGED] {
        let mut g = game(2);
        let (bear, shrouded) = (put(&mut g, &BEAR), put(&mut g, &SHROUDED));
        resolve(&mut g, spell, &[at(shrouded, 0), at(bear, 0)]);
        assert_eq!(counted(&g, bear), 0);
        yes(&mut g);
        assert_eq!((counted(&g, bear), counted(&g, shrouded)), (1, 0), "{}", spell.name);
        assert!(g.state.stack.is_empty());
    }
}

/// A target that was illegal as the resolution began is not affected, though what made it illegal ends midway; of twenty, more
/// than an item holds itself, each keeps its own answer.
#[test]
fn a_target_illegal_as_the_resolution_began_stays_illegal() {
    for n in [2, 20] {
        let mut g = game(2);
        let ids: Vec<ObjectId> = (0..n).map(|i| put(&mut g, if i % 3 == 1 { &SHROUDED } else { &BEAR })).collect();
        let targets: Vec<_> = ids.iter().map(|&id| at(id, 0)).collect();
        resolve(&mut g, &UNSHROUDS, &targets);
        for (i, &id) in ids.iter().enumerate() {
            assert_eq!(counted(&g, id), i32::from(i % 3 != 1), "target {i} of {n}");
        }
    }
}

/// Each mode is carried out with its part of the one check, made before the first (CR 608.2b).
#[test]
fn the_targets_of_every_mode_are_checked_before_the_first() {
    let mut g = game(2);
    let [a, d] = [0; 2].map(|_| put(&mut g, &BEAR));
    let [b, c] = [0; 2].map(|_| put(&mut g, &SHROUDED));
    resolve(&mut g, &MODES, &[at(a, 0), at(b, 1), at(c, 2), at(d, 3)]);
    assert_eq!([a, b, c, d].map(|id| counted(&g, id)), [1, 0, 0, 1]);
}

/// Each half of a fused spell has its part of the one check, beside its part of what was divided (CR 601.2d, 702.102d): the
/// left half's loss of shroud makes no target of the right half legal.
#[test]
fn the_targets_of_both_fused_halves_are_checked_before_the_first() {
    let mut g = game(2);
    let [a, d] = [0; 2].map(|_| put(&mut g, &BEAR));
    let [b, c] = [0; 2].map(|_| put(&mut g, &SHROUDED));
    resolve_divided(&mut g, &FUSED, &[at(b, 0), at(a, 1), at(d, 2), at(c, 3)], &[1, 2, 3, 4]);
    assert_eq!([a, b, c, d].map(|id| counted(&g, id)), [21, 0, 0, 31]);
}

/// A target that stops being a creature is still the target: it gets the counter, but no damage, which only a battle, creature
/// or planeswalker can be dealt (CR 120.1a).
#[test]
fn a_target_no_longer_a_creature_is_dealt_no_damage_but_is_still_acted_on() {
    let mut g = game(2);
    let bear = put(&mut g, &BEAR);
    resolve(&mut g, &LANDS, &[at(bear, 0)]);
    assert_eq!((counted(&g, bear), g.state.obj(bear).damage), (1, 0));
    assert!(!g.log.iter().any(|r| matches!(r.event, Event::Damage { .. })));
}

/// One that phased out (CR 702.26b), or left and came back as another object (CR 400.7), is not there to be acted on.
#[test]
fn a_target_gone_midway_is_not_acted_on() {
    for spell in [&PHASES, &EXILES] {
        let mut g = game(2);
        let (gone, stays) = (put(&mut g, &BEAR), put(&mut g, &BEAR));
        resolve(&mut g, spell, &[at(gone, 0), at(stays, 1)]);
        assert_eq!((counted(&g, gone), counted(&g, stays)), (0, 1), "{}", spell.name);
    }
}

/// A player the resolution gives hexproof is still its target; one who concedes midway is gone (CR 800.4a).
#[test]
fn a_target_player_given_hexproof_is_still_the_target_unless_they_leave() {
    for concedes in [false, true] {
        let mut g = game(3);
        resolve(&mut g, &PROTECTS, &[(Target::Player(THEM), 0)]);
        if concedes {
            g.concede(THEM);
        }
        yes(&mut g);
        assert_eq!(g.state.player(YOU).life, if concedes { 20 } else { 27 });
    }
}

/// "You control the player while that spell is resolving" (CR 724.2) begins before the spell's first instruction and ends after its
/// last, each judged apart from what the spell does (CR 603.8, 608.2c; the game verifies it): with a question the run is redone
/// for, with one it goes on from in stages, and with an instruction after the spell has left the stack.
#[test]
fn the_control_of_a_player_while_a_spell_resolves_ends_with_it() {
    for spell in [&ASKS, &STAGED, &LEAVES] {
        let mut g = game(2);
        let bear = put(&mut g, &BEAR);
        let card = g.cards.id_of(spell);
        let id = g.state.push_obj(Obj::new(card, THEM, Zone::STACK));
        g.state.zone_push(Zone::STACK, id);
        let mut item = stack_item(StackKind::Spell, id, AbilityRef { card, index: 0 }, THEM, &[]);
        g.state.set_item_targets(&mut item, &[Target::Object(bear)], &[0], &[]);
        g.state.stack_push(item);
        let serial = g.state.stack.last().unwrap().serial;
        let timestamp = g.state.timestamp();
        let kind = EffectKind::ControlNext { player: THEM, window: cantrip_state::ControlWindow::Resolution };
        g.state.effect_push(ContinuousEffect { source: id, controller: YOU, timestamp, affected: id, kind, duration: Duration::Indefinite, words: Words::NONE });
        g.state.frame_push(Frame::new(FrameKind::Resolve { serial }));
        g.run();
        if !std::ptr::eq(spell, &LEAVES) {
            assert_eq!(g.state.player_controller(THEM), YOU, "{} asks", spell.name);
            yes(&mut g);
        }
        assert!(g.state.stack.is_empty());
        assert_eq!(g.state.player_controller(THEM), THEM, "{} has resolved", spell.name);
        let controlled: Vec<PlayerId> = g.log.iter().filter_map(|r| if let Event::PlayerControlled { controller, .. } = r.event { Some(controller) } else { None }).collect();
        assert_eq!(controlled, [YOU, THEM], "{}", spell.name);
    }
}
