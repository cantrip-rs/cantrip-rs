//! Copying and choosing new targets (CR 707.10c, 115.7d-e).
use crate::{ops, Cx, Game, Setup};
use crate::actions::stack_item;
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);
fn creature(q: &dyn Query, _: &Asker, t: Target) -> bool {
    t.object().is_some_and(|id| q.is_on_battlefield(id) && q.chars(id).is(CardType::Creature))
}
fn your_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    creature(q, asker, t) && t.object().is_some_and(|id| q.controller(id) == asker.controller)
}
fn nothing(_: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> { Ok(()) }
static CREATURE: CardDef = CardDef { name: "Retarget creature", types: TypeSet::of(&[CardType::Creature]), power: Some(1), toughness: Some(1), ..CardDef::BLANK };
fn itself(_: &dyn LayerQuery, source: ObjectId, object: ObjectId, _: &Chars) -> bool { source == object }
fn protection_red(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.protection = chars.protection.with(Color::Red);
}
static PROTECTED_RED: CardDef = CardDef {
    name: "Retarget protection from red", statics: &[static_ability(Layer::Ability, itself, protection_red, "Protection from red")],
    ..CREATURE
};
static HEXPROOF: CardDef = CardDef { name: "Retarget hexproof creature", keywords: Keywords::of(&[Keyword::Hexproof]), ..CREATURE };
fn another_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    creature(q, asker, t) && !q.chosen_targets().contains(&t)
}
fn creature_controlled_by_first_targets_controller(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let Some(first) = q.chosen_targets().first().and_then(|target| target.object()) else { return false };
    creature(q, asker, t) && t.object().is_some_and(|id| q.controller(id) == q.controller(first))
}
static DEPENDENT_TARGETS: CardDef = CardDef { name: "Retarget dependent creatures", types: TypeSet::of(&[CardType::Instant]), spell: spell(&[target(creature), target(creature_controlled_by_first_targets_controller)], nothing), ..CardDef::BLANK };
static TWO_TARGETS: CardDef = CardDef { name: "Retarget two creatures", types: TypeSet::of(&[CardType::Instant]), spell: spell(&[target(creature), target(another_creature)], nothing), ..CardDef::BLANK };
static SPELL: CardDef = CardDef { name: "Retarget spell", types: TypeSet::of(&[CardType::Instant]), spell: spell(&[target(creature)], nothing), ..CardDef::BLANK };
fn creature_ability(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let Target::Ability(serial) = t else { return false };
    q.state().stack.iter().any(|item| item.serial == serial && item.kind == StackKind::Activated
        && item.controller == asker.controller && q.chars(item.object).is(CardType::Creature))
}
static COPIER: CardDef = CardDef { name: "Retarget ability copier", abilities: &[ability(Cost::NONE, nothing, "Copy target ability").targets(&[target(creature_ability)])], ..CREATURE };
static BLUE_SPELL: CardDef = CardDef { name: "Retarget blue spell", colors: Some(ColorSet::of(Color::Blue)), ..SPELL };
static YOUR_SPELL: CardDef = CardDef { name: "Retarget your creature spell", spell: spell(&[target(your_creature)], nothing), ..SPELL };
fn game() -> Game {
    let table = Box::leak(Box::new(CardTable::new([&CREATURE, &HEXPROOF, &PROTECTED_RED, &SPELL, &BLUE_SPELL, &YOUR_SPELL, &COPIER, &TWO_TARGETS, &DEPENDENT_TARGETS, &CHOICE_WATCHER])));
    let mut g = Game::new(table, &Setup { decks: vec![vec![], vec![]], ..Default::default() });
    g.state.frame_push(Frame::new(FrameKind::Resolve { serial: 1 }));
    g
}
fn put(g: &mut Game, card: &'static CardDef, player: PlayerId, zone: Zone) -> ObjectId {
    let id = g.state.push_obj(Obj::new(g.cards.id_of(card), player, zone));
    g.state.zone_push(zone, id);
    if !card.statics.is_empty() { g.state.see_statics(); }
    id
}
fn cx(g: &mut Game) -> Cx<'_> {
    Cx { g, frame: 0, cursor: 0, mana_source: None, entering: None, lineage: vec![], damage: None, asked_at: None, doer: None, producing: None, reached: None }
}
fn on_stack(g: &mut Game, card: &'static CardDef, controller: PlayerId, target: ObjectId) -> ObjectId {
    let spell = put(g, card, controller, Zone::STACK);
    g.state.stack_push(stack_item(StackKind::Spell, spell, AbilityRef { card: g.cards.id_of(card), index: u8::MAX }, controller, &[Target::Object(target)]));
    spell
}
#[test]
fn copying_may_keep_an_illegal_original_target_even_when_other_targets_exist() {
    let mut g = game();
    let protected = put(&mut g, &HEXPROOF, YOU, Zone::BATTLEFIELD);
    let legal = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    let original = on_stack(&mut g, &SPELL, YOU, protected);
    let _ = ops::copy_spell(&mut cx(&mut g), original, THEM, true);
    let request = g.state.agenda[0].pending.as_ref().expect("the copier can choose");
    let RequestKind::ChooseTarget { candidates, least, optional, replacing, source, ability, label, .. } = &request.kind else { panic!("unexpected prompt {:?}", request.kind) };
    assert!(candidates.contains(&Target::Object(legal)));
    assert!(!candidates.contains(&Target::Object(protected)), "an illegal original is not a new target candidate");
    assert!(*optional && *least == 0, "keeping the illegal original must be an available answer");
    // The copy is not the spell it copies (CR 707.10c): the question names the original, and says the targets are a spell
    // copy's.
    assert_eq!(*replacing, Some(Retargeting { index: 0, current: Target::Object(protected), copy: Some(StackKind::Spell) }));
    assert_eq!((*ability, *source), (None, original));
    assert_eq!(*label, "Choose a new target for the copy, or none to keep the one it copied.");
}
#[test]
fn choosing_player_does_not_replace_the_spells_controller_for_target_legality() {
    let mut g = game();
    let current = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    let own = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    let theirs = put(&mut g, &CREATURE, THEM, Zone::BATTLEFIELD);
    let original = on_stack(&mut g, &YOUR_SPELL, YOU, current);
    let _ = ops::choose_new_targets(&mut cx(&mut g), Target::Object(original), THEM);
    let request = g.state.agenda[0].pending.as_ref().expect("the chooser has a choice");
    let RequestKind::ChooseTarget { candidates, ability, source, label, .. } = &request.kind else { panic!("unexpected prompt") };
    assert!(candidates.contains(&Target::Object(own)));
    assert!(!candidates.contains(&Target::Object(theirs)));
    // A spell is named by its own object; no ability is named apart from it.
    assert_eq!((*ability, *source), (None, original));
    assert_eq!(*label, "Choose a new target or none to keep the current one.");
}

#[test]
fn ability_copy_is_not_on_stack_or_an_option_while_targets_are_chosen() {
    // Echo, Perceptive Prodigy's ability can itself be copied by another copy effect.
    // Its copy cannot target itself (CR 115.5, 707.10c).
    let mut g = game();
    let source = put(&mut g, &COPIER, YOU, Zone::BATTLEFIELD);
    let other = stack_item(StackKind::Activated, source, AbilityRef { card: g.cards.id_of(&COPIER), index: 0 }, YOU, &[]);
    g.state.stack_push(other);
    let other_serial = g.state.stack[0].serial;
    let original = stack_item(StackKind::Activated, source, AbilityRef { card: g.cards.id_of(&COPIER), index: 0 }, YOU, &[Target::Ability(other_serial)]);
    g.state.stack_push(original);
    let original_serial = g.state.stack[1].serial;
    let _ = ops::copy_ability(&mut cx(&mut g), Target::Ability(original_serial), YOU, true);
    let request = g.state.agenda[0].pending.as_ref().expect("other abilities offer a choice");
    let RequestKind::ChooseTarget { candidates, ability, source: named, label, replacing, .. } = &request.kind else { panic!("unexpected prompt") };
    assert!(candidates.contains(&Target::Ability(original_serial)));
    assert_eq!(g.state.stack.len(), 2, "a copy is put on the stack after its targets are chosen");
    // The copy is not the ability it copies (CR 707.10c): the question names no ability on the stack, and says the targets
    // are an activated ability's copy's.
    assert_eq!((*ability, *named), (None, source));
    assert_eq!(replacing.and_then(|r| r.copy), Some(StackKind::Activated));
    assert_eq!(*label, "Choose a new target for the copy, or none to keep the one it copied.");
}

#[test]
fn copy_can_keep_or_change_an_illegal_original_target() {
    for change in [false, true] {
        let mut g = game();
        let protected = put(&mut g, &HEXPROOF, YOU, Zone::BATTLEFIELD);
        let legal = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
        let original = on_stack(&mut g, &SPELL, YOU, protected);
        let answer = if change { vec![Target::Object(legal)] } else { vec![] };
        g.state.update_frame(0, |f| f.answers.push((Some(THEM), Answer::Targets(answer))));
        let copy = ops::copy_spell(&mut cx(&mut g), original, THEM, true).unwrap().unwrap();
        let copied = g.state.stack.iter().find(|i| i.object == copy).unwrap();
        assert_eq!(g.state.targets(copied), &[Target::Object(if change { legal } else { protected })]);
    }
}

fn two_target_spell(g: &mut Game, first: ObjectId, second: ObjectId) -> ObjectId {
    let id = put(g, &TWO_TARGETS, YOU, Zone::STACK);
    let mut item = stack_item(StackKind::Spell, id, AbilityRef { card: g.cards.id_of(&TWO_TARGETS), index: u8::MAX }, YOU, &[Target::Object(first), Target::Object(second)]);
    item.inline_spec_of[1] = 1;
    g.state.stack_push(item);
    id
}
#[test]
fn two_targets_can_swap_when_the_completed_set_is_legal() {
    let mut g = game();
    let first = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    let second = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    let spell = two_target_spell(&mut g, first, second);
    let mut original = g.state.stack[0];
    g.state.set_item_targets(&mut original, &[Target::Object(first), Target::Object(second)], &[0, 1], &[1, 2]);
    g.state.stack_set(0, original);
    g.state.update_frame(0, |f| {
        f.answers.push((Some(YOU), Answer::Targets(vec![Target::Object(second)])));
        f.answers.push((Some(YOU), Answer::Targets(vec![Target::Object(first)])));
    });
    let copy = ops::copy_spell(&mut cx(&mut g), spell, YOU, true).unwrap().unwrap();
    let copied = g.state.stack.iter().find(|i| i.object == copy).unwrap();
    assert_eq!(g.state.targets(copied), &[Target::Object(second), Target::Object(first)]);
    assert_eq!(g.state.shares(copied), &[1, 2], "retargeting preserves the original division");
}
#[test]
fn one_illegal_target_can_stay_while_another_changes() {
    let mut g = game();
    let first = put(&mut g, &HEXPROOF, YOU, Zone::BATTLEFIELD);
    let second = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    let third = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    let spell = two_target_spell(&mut g, first, second);
    g.state.update_frame(0, |f| {
        f.answers.push((Some(THEM), Answer::Targets(vec![])));
        f.answers.push((Some(THEM), Answer::Targets(vec![Target::Object(third)])));
    });
    let copy = ops::copy_spell(&mut cx(&mut g), spell, THEM, true).unwrap().unwrap();
    let copied = g.state.stack.iter().find(|i| i.object == copy).unwrap();
    assert_eq!(g.state.targets(copied), &[Target::Object(first), Target::Object(third)]);
}

#[test]
fn copy_can_keep_a_target_that_has_left_and_returned_as_a_new_object() {
    let mut g = game();
    let stale = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    let returned = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    let spell = on_stack(&mut g, &SPELL, YOU, stale);
    g.state.zone_remove(Zone::BATTLEFIELD, stale);
    g.state.update_obj(stale, |o| o.became = Some(returned));
    g.state.update_frame(0, |f| f.answers.push((Some(THEM), Answer::Targets(vec![]))));
    let copy = ops::copy_spell(&mut cx(&mut g), spell, THEM, true).unwrap().unwrap();
    let copied = g.state.stack.iter().find(|i| i.object == copy).unwrap();
    assert_eq!(g.state.targets(copied), &[Target::Object(stale)]);
    assert!(!crate::resolve::target_legal(g.cards, &g.state, &g.log, copied, 0));
}

#[test]
fn invalid_completed_assignment_is_rejected_then_can_be_retried() {
    let mut g = game();
    let first = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    let second = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    let _third = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    let spell = two_target_spell(&mut g, first, second);
    g.state.update_frame(0, |f| {
        f.answers.push((Some(YOU), Answer::Targets(vec![Target::Object(second)])));
        f.answers.push((Some(YOU), Answer::Targets(vec![])));
        f.answers.push((Some(YOU), Answer::Targets(vec![])));
        f.answers.push((Some(YOU), Answer::Targets(vec![])));
    });
    let copy = ops::copy_spell(&mut cx(&mut g), spell, YOU, true).unwrap().unwrap();
    let copied = g.state.stack.iter().find(|i| i.object == copy).unwrap();
    assert_eq!(g.state.targets(copied), &[Target::Object(first), Target::Object(second)]);
}

#[test]
fn an_ability_copy_may_keep_its_original_target() {
    let mut g = game();
    let source = put(&mut g, &COPIER, YOU, Zone::BATTLEFIELD);
    let other = stack_item(StackKind::Activated, source, AbilityRef { card: g.cards.id_of(&COPIER), index: 0 }, YOU, &[]);
    g.state.stack_push(other);
    let other_serial = g.state.stack[0].serial;
    let original = stack_item(StackKind::Activated, source, AbilityRef { card: g.cards.id_of(&COPIER), index: 0 }, YOU, &[Target::Ability(other_serial)]);
    g.state.stack_push(original);
    let original_serial = g.state.stack[1].serial;
    g.state.update_frame(0, |f| f.answers.push((Some(YOU), Answer::Targets(vec![]))));
    let copied_serial = ops::copy_ability(&mut cx(&mut g), Target::Ability(original_serial), YOU, true).unwrap().unwrap();
    let copied = g.state.stack.iter().find(|i| i.serial == copied_serial).unwrap();
    assert_ne!(copied_serial, original_serial);
    assert_eq!(g.state.targets(copied), &[Target::Ability(other_serial)]);
}

#[test]
fn a_red_copy_can_keep_a_protection_from_red_target_or_change_it() {
    // Fork's exception makes the copy red without changing the original spell.
    for change in [false, true] {
        let mut g = game();
        let protected = put(&mut g, &PROTECTED_RED, YOU, Zone::BATTLEFIELD);
        let legal = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
        let original = on_stack(&mut g, &BLUE_SPELL, YOU, protected);
        assert!(crate::resolve::target_legal(g.cards, &g.state, &g.log, &g.state.stack[0], 0));
        let values = g.copiable_values(original).colored(ColorSet::of(Color::Red));
        let answer = if change { vec![Target::Object(legal)] } else { vec![] };
        g.state.update_frame(0, |f| f.answers.push((Some(THEM), Answer::Targets(answer))));
        let copy = ops::copy_spell_as(&mut cx(&mut g), original, THEM, true, Some(values)).unwrap().unwrap();
        let copied = g.state.stack.iter().find(|i| i.object == copy).unwrap();
        assert_eq!(g.chars(original).colors, ColorSet::of(Color::Blue));
        assert_eq!(g.chars(copy).colors, ColorSet::of(Color::Red));
        assert_eq!(g.state.targets(copied), &[Target::Object(if change { legal } else { protected })]);
        assert_eq!(crate::resolve::target_legal(g.cards, &g.state, &g.log, copied, 0), change);
    }
}

#[test]
fn a_later_target_is_offered_using_the_new_earlier_target() {
    // Goblin Welder's second target likewise depends on the first target's controller.
    let mut g = game();
    let own_first = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    let own_second = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    let their_first = put(&mut g, &CREATURE, THEM, Zone::BATTLEFIELD);
    let their_second = put(&mut g, &CREATURE, THEM, Zone::BATTLEFIELD);
    let id = put(&mut g, &DEPENDENT_TARGETS, YOU, Zone::STACK);
    let mut item = stack_item(StackKind::Spell, id, AbilityRef { card: g.cards.id_of(&DEPENDENT_TARGETS), index: u8::MAX }, YOU, &[Target::Object(own_first), Target::Object(own_second)]);
    item.inline_spec_of[1] = 1;
    g.state.stack_push(item);
    g.state.update_frame(0, |f| {
        f.answers.push((Some(YOU), Answer::Targets(vec![Target::Object(their_first)])));
        f.answers.push((Some(YOU), Answer::Targets(vec![Target::Object(their_second)])));
    });
    let copy = ops::copy_spell(&mut cx(&mut g), id, YOU, true).unwrap().unwrap();
    let copied = g.state.stack.iter().find(|i| i.object == copy).unwrap();
    assert_eq!(g.state.targets(copied), &[Target::Object(their_first), Target::Object(their_second)]);
}


// "You may choose new targets for target spell or ability" (Deflecting Swat) on an activated or a triggered ability
// (CR 115.7d-f).
static ABILITY_PINGER: CardDef = CardDef {
    name: "Retarget activated ability",
    abilities: &[ability(Cost::NONE, nothing, "Target creature you control.").targets(&[target(your_creature)])],
    ..CREATURE
};
fn whenever_anything_happens(_: &dyn Query, _: ObjectId, _: &Event) -> Option<Fired> { None }
static TRIGGER_TWO: CardDef = CardDef {
    name: "Retarget triggered ability",
    abilities: &[triggered(cantrip_api::when(EventMask::ZONE_CHANGE, whenever_anything_happens), nothing, "Target creature and another target creature.")
        .targets(&[target(creature), target(another_creature)])],
    ..CREATURE
};
static TRIGGER_NONE: CardDef = CardDef {
    name: "Retarget untargeted trigger",
    abilities: &[triggered(cantrip_api::when(EventMask::ZONE_CHANGE, whenever_anything_happens), nothing, "Do nothing.")],
    ..CREATURE
};
fn retarget_game() -> Game {
    let table = Box::leak(Box::new(CardTable::new([&CREATURE, &HEXPROOF, &ABILITY_PINGER, &TRIGGER_TWO, &TRIGGER_NONE])));
    let mut g = Game::new(table, &Setup { decks: vec![vec![], vec![]], ..Default::default() });
    g.state.frame_push(Frame::new(FrameKind::Resolve { serial: 1 }));
    g
}
/// `card`'s first ability on the stack as `kind`, controlled by its controller, with `targets` (one per slot, each its
/// own instance of "target") and each one's share of a divided total, if any; its serial.
fn ability_on_stack(g: &mut Game, source: ObjectId, card: &'static CardDef, kind: StackKind, targets: &[Target], shares: &[u32]) -> u32 {
    ability_on_stack_for(g, source, card, kind, YOU, targets, shares)
}
/// `ability_on_stack`, controlled by `controller`.
fn ability_on_stack_for(g: &mut Game, source: ObjectId, card: &'static CardDef, kind: StackKind, controller: PlayerId, targets: &[Target], shares: &[u32]) -> u32 {
    let mut item = stack_item(kind, source, AbilityRef { card: g.cards.id_of(card), index: 0 }, controller, targets);
    let of: Vec<u8> = (0..targets.len() as u8).collect();
    g.state.set_item_targets(&mut item, targets, &of, shares);
    g.state.stack_push(item);
    g.state.stack.last().unwrap().serial
}
fn became_target(g: &Game, target: ObjectId) -> Vec<(ObjectId, PlayerId, bool)> {
    g.log.iter().filter_map(|r| match r.event {
        Event::BecameTarget { target: t, by, controller, ability, .. } if t == Target::Object(target) => Some((by, controller, ability)),
        _ => None,
    }).collect()
}

#[test]
fn an_activated_abilitys_target_may_be_changed_judged_as_its_own_controllers() {
    let mut g = retarget_game();
    let source = put(&mut g, &ABILITY_PINGER, YOU, Zone::BATTLEFIELD);
    let current = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    let own = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    let theirs = put(&mut g, &CREATURE, THEM, Zone::BATTLEFIELD);
    let serial = ability_on_stack(&mut g, source, &ABILITY_PINGER, StackKind::Activated, &[Target::Object(current)], &[]);
    // The opponent chooses; "creature you control" is still the ability's controller's (CR 115.7d).
    assert!(ops::choose_new_targets(&mut cx(&mut g), Target::Ability(serial), THEM).is_err(), "the chooser is asked");
    let request = g.state.agenda[0].pending.as_ref().expect("the chooser has a choice");
    assert_eq!(request.player, THEM);
    let RequestKind::ChooseTarget { candidates, replacing, optional, least, source: named, ability, label, .. } = &request.kind else { panic!("unexpected prompt {:?}", request.kind) };
    assert_eq!(*replacing, Some(Retargeting { index: 0, current: Target::Object(current), copy: None }), "no copy: the ability on the stack");
    assert!(*optional && *least == 0, "the current target may be kept");
    assert_eq!(*named, source, "the prompt names the ability's source");
    assert_eq!(*ability, Some(serial), "and the ability itself, apart from any other of its source's");
    assert_eq!(*label, "Choose a new target or none to keep the current one.");
    assert!(candidates.contains(&Target::Object(own)) && !candidates.contains(&Target::Object(theirs)));
    assert!(!candidates.contains(&Target::Object(current)));

    let mut g = retarget_game();
    let source = put(&mut g, &ABILITY_PINGER, YOU, Zone::BATTLEFIELD);
    let current = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    let own = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    let serial = ability_on_stack(&mut g, source, &ABILITY_PINGER, StackKind::Activated, &[Target::Object(current)], &[]);
    g.state.update_frame(0, |f| f.answers.push((Some(THEM), Answer::Targets(vec![Target::Object(own)]))));
    ops::choose_new_targets(&mut cx(&mut g), Target::Ability(serial), THEM).unwrap();
    let item = g.state.stack.iter().find(|i| i.serial == serial).unwrap();
    assert_eq!(g.state.targets(item), &[Target::Object(own)]);
    assert_eq!(g.state.stack.len(), 1, "the ability itself is changed, not copied");
    // The new target becomes a target of the ability, its controller's (CR 602.2b); the old one does not again.
    assert_eq!(became_target(&g, own), vec![(source, YOU, true)]);
    assert!(became_target(&g, current).is_empty());
}

#[test]
fn a_triggered_abilitys_two_targets_may_swap_only_the_final_set_being_judged() {
    // CR 115.7e's Arc Trail example, on a triggered ability: changing the first target to the second makes an intermediate
    // set that "another target creature" forbids, but only the completed swap is judged.
    let mut g = retarget_game();
    let source = put(&mut g, &TRIGGER_TWO, YOU, Zone::BATTLEFIELD);
    let first = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    let second = put(&mut g, &CREATURE, THEM, Zone::BATTLEFIELD);
    let serial = ability_on_stack(&mut g, source, &TRIGGER_TWO, StackKind::Triggered, &[Target::Object(first), Target::Object(second)], &[1, 2]);
    g.state.update_frame(0, |f| {
        f.answers.push((Some(YOU), Answer::Targets(vec![Target::Object(second)])));
        f.answers.push((Some(YOU), Answer::Targets(vec![Target::Object(first)])));
    });
    ops::choose_new_targets(&mut cx(&mut g), Target::Ability(serial), YOU).unwrap();
    let item = g.state.stack.iter().find(|i| i.serial == serial).unwrap();
    assert_eq!(g.state.targets(item), &[Target::Object(second), Target::Object(first)]);
    assert_eq!(g.state.shares(item), &[1, 2], "the division stays as it was (CR 115.7f)");
    // Both were its targets already: neither becomes one again.
    assert!(became_target(&g, first).is_empty() && became_target(&g, second).is_empty());
}

#[test]
fn a_triggered_abilitys_illegal_target_may_stay_while_its_other_changes() {
    let mut g = retarget_game();
    let source = put(&mut g, &TRIGGER_TWO, YOU, Zone::BATTLEFIELD);
    // Their hexproof creature is no legal target of your ability now (CR 702.11b), and may still be kept (CR 115.7d).
    let hexproof = put(&mut g, &HEXPROOF, THEM, Zone::BATTLEFIELD);
    let second = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    let third = put(&mut g, &CREATURE, THEM, Zone::BATTLEFIELD);
    let serial = ability_on_stack(&mut g, source, &TRIGGER_TWO, StackKind::Triggered, &[Target::Object(hexproof), Target::Object(second)], &[]);
    g.state.update_frame(0, |f| {
        f.answers.push((Some(YOU), Answer::Targets(vec![])));
        f.answers.push((Some(YOU), Answer::Targets(vec![Target::Object(third)])));
    });
    ops::choose_new_targets(&mut cx(&mut g), Target::Ability(serial), YOU).unwrap();
    let item = *g.state.stack.iter().find(|i| i.serial == serial).unwrap();
    assert_eq!(g.state.targets(&item), &[Target::Object(hexproof), Target::Object(third)]);
    assert!(!crate::resolve::target_legal(g.cards, &g.state, &g.log, &item, 0));
    assert_eq!(became_target(&g, third), vec![(source, YOU, true)]);
    assert!(became_target(&g, hexproof).is_empty());
}

#[test]
fn an_ability_without_targets_or_named_by_its_sources_object_is_left_alone() {
    let mut g = retarget_game();
    let source = put(&mut g, &TRIGGER_NONE, YOU, Zone::BATTLEFIELD);
    put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    let serial = ability_on_stack(&mut g, source, &TRIGGER_NONE, StackKind::Triggered, &[], &[]);
    let before = g.state.stack.clone();
    ops::choose_new_targets(&mut cx(&mut g), Target::Ability(serial), YOU).unwrap();
    assert!(g.state.agenda[0].pending.is_none(), "nothing is asked");
    assert_eq!(g.state.stack, before);
    // The ability is not its source: naming the source object finds no spell.
    let pinger = put(&mut g, &ABILITY_PINGER, YOU, Zone::BATTLEFIELD);
    let current = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    ability_on_stack(&mut g, pinger, &ABILITY_PINGER, StackKind::Activated, &[Target::Object(current)], &[]);
    ops::choose_new_targets(&mut cx(&mut g), Target::Object(pinger), YOU).unwrap();
    assert!(g.state.agenda[0].pending.is_none(), "nothing is asked");
}

#[test]
fn the_ability_named_is_changed_and_not_another_of_its_sources() {
    // Two activations of one permanent's ability on the stack (Walking Ballista's, twice): each is its own ability, and
    // only the one named gets new targets.
    let mut g = retarget_game();
    let source = put(&mut g, &ABILITY_PINGER, YOU, Zone::BATTLEFIELD);
    let first = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    let second = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    let new = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    let lower = ability_on_stack(&mut g, source, &ABILITY_PINGER, StackKind::Activated, &[Target::Object(first)], &[]);
    let upper = ability_on_stack(&mut g, source, &ABILITY_PINGER, StackKind::Activated, &[Target::Object(second)], &[]);
    g.state.update_frame(0, |f| f.answers.push((Some(YOU), Answer::Targets(vec![Target::Object(new)]))));
    ops::choose_new_targets(&mut cx(&mut g), Target::Ability(lower), YOU).unwrap();
    let targets_of = |serial: u32| g.state.targets(g.state.stack.iter().find(|i| i.serial == serial).unwrap()).to_vec();
    assert_eq!(targets_of(lower), vec![Target::Object(new)]);
    assert_eq!(targets_of(upper), vec![Target::Object(second)]);
}

#[test]
fn the_question_names_the_ability_asked_about_not_another_of_its_source_and_not_only_a_source_gone() {
    // Two abilities of one source on the stack, both targeting the same creature: the question about the lower one names
    // it, so whoever chooses is told which it is (CR 115.7d); and so does the question about an ability whose source has
    // left the battlefield (CR 113.7a), which names a source no longer there.
    for upper_asked in [false, true] {
        let mut g = retarget_game();
        let source = put(&mut g, &ABILITY_PINGER, YOU, Zone::BATTLEFIELD);
        let current = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
        put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
        let lower = ability_on_stack(&mut g, source, &ABILITY_PINGER, StackKind::Activated, &[Target::Object(current)], &[]);
        let upper = ability_on_stack(&mut g, source, &ABILITY_PINGER, StackKind::Activated, &[Target::Object(current)], &[]);
        ops::move_to(&mut cx(&mut g), source, Zone::graveyard(YOU));
        let asked = if upper_asked { upper } else { lower };
        assert!(ops::choose_new_targets(&mut cx(&mut g), Target::Ability(asked), YOU).is_err(), "the chooser is asked");
        let request = g.state.agenda[0].pending.as_ref().expect("the chooser has a choice");
        let RequestKind::ChooseTarget { ability, .. } = &request.kind else { panic!("unexpected prompt {:?}", request.kind) };
        assert_eq!(*ability, Some(asked));
    }
}

#[test]
fn an_ability_controlled_by_another_than_its_sources_controller_is_judged_as_its_own() {
    // Its controller activated it, then lost the permanent (CR 113.8, 602.2): "you" in "target creature you control" is
    // still the ability's controller, not its source's, whoever chooses (CR 115.7d).
    let mut g = retarget_game();
    let source = put(&mut g, &ABILITY_PINGER, YOU, Zone::BATTLEFIELD);
    let current = put(&mut g, &CREATURE, THEM, Zone::BATTLEFIELD);
    let theirs = put(&mut g, &CREATURE, THEM, Zone::BATTLEFIELD);
    let own = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    let serial = ability_on_stack_for(&mut g, source, &ABILITY_PINGER, StackKind::Activated, THEM, &[Target::Object(current)], &[]);
    assert!(ops::choose_new_targets(&mut cx(&mut g), Target::Ability(serial), YOU).is_err(), "the chooser is asked");
    let request = g.state.agenda[0].pending.as_ref().expect("the chooser has a choice");
    assert_eq!(request.player, YOU);
    let RequestKind::ChooseTarget { candidates, .. } = &request.kind else { panic!("unexpected prompt {:?}", request.kind) };
    assert!(candidates.contains(&Target::Object(theirs)) && !candidates.contains(&Target::Object(own)));
}

#[test]
fn an_ability_whose_source_has_left_the_battlefield_may_still_get_new_targets() {
    // "When this dies, ..." on the stack, or an ability whose source was destroyed in response: the ability exists apart
    // from its source (CR 113.7a), and the new target becomes a target of it, by its source as it last was.
    let mut g = retarget_game();
    let source = put(&mut g, &ABILITY_PINGER, YOU, Zone::BATTLEFIELD);
    let current = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    let own = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    let serial = ability_on_stack(&mut g, source, &ABILITY_PINGER, StackKind::Activated, &[Target::Object(current)], &[]);
    ops::move_to(&mut cx(&mut g), source, Zone::graveyard(YOU));
    assert!(g.state.obj(source).became.is_some(), "the source is a new object in the graveyard (CR 400.7)");
    g.state.update_frame(0, |f| f.answers.push((Some(YOU), Answer::Targets(vec![Target::Object(own)]))));
    ops::choose_new_targets(&mut cx(&mut g), Target::Ability(serial), YOU).unwrap();
    let item = g.state.stack.iter().find(|i| i.serial == serial).unwrap();
    assert_eq!(g.state.targets(item), &[Target::Object(own)]);
    assert_eq!(became_target(&g, own), vec![(source, YOU, true)]);
}

/// A target THEM may be given: not a creature YOU control.
fn not_yours(q: &dyn Query, target: Target) -> bool {
    target.object().is_none_or(|id| q.controller(id) != YOU)
}
fn targets_of(g: &Game, spell: ObjectId) -> Vec<Target> {
    g.state.targets(g.state.stack.iter().find(|i| i.object == spell).unwrap()).to_vec()
}
/// Reselecting at random takes only what is allowed and legal, though the current target is legal: no player is asked.
#[test]
fn reselecting_at_random_moves_the_target_to_the_only_one_allowed() {
    let mut g = game();
    let current = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    put(&mut g, &HEXPROOF, THEM, Zone::BATTLEFIELD);
    let theirs = put(&mut g, &CREATURE, THEM, Zone::BATTLEFIELD);
    let spell = on_stack(&mut g, &SPELL, YOU, current);
    ops::reselect_targets_at_random(&mut cx(&mut g), Target::Object(spell), &not_yours);
    assert_eq!(targets_of(&g, spell), [Target::Object(theirs)]);
    assert!(g.state.agenda[0].pending.is_none(), "nobody chooses");
}
/// With no target that is both legal and allowed the current one stays, legal or not.
#[test]
fn reselecting_at_random_with_nothing_allowed_leaves_the_target() {
    for current in [&CREATURE, &HEXPROOF] {
        let mut g = game();
        let current = put(&mut g, current, YOU, Zone::BATTLEFIELD);
        put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
        let spell = on_stack(&mut g, &SPELL, THEM, current);
        ops::reselect_targets_at_random(&mut cx(&mut g), Target::Object(spell), &not_yours);
        assert_eq!(targets_of(&g, spell), [Target::Object(current)]);
    }
}
/// Each instance of "target" is reselected on its own, the second against what the first became (CR 115.7a), and a divided
/// total keeps its division (CR 115.7f).
#[test]
fn reselecting_at_random_reselects_each_instance_of_target() {
    let mut g = game();
    let first = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    let second = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    let theirs = [put(&mut g, &CREATURE, THEM, Zone::BATTLEFIELD), put(&mut g, &CREATURE, THEM, Zone::BATTLEFIELD)].map(Target::Object);
    let spell = two_target_spell(&mut g, first, second);
    let mut item = g.state.stack[0];
    g.state.set_item_targets(&mut item, &[Target::Object(first), Target::Object(second)], &[0, 1], &[1, 2]);
    g.state.stack_set(0, item);
    ops::reselect_targets_at_random(&mut cx(&mut g), Target::Object(spell), &not_yours);
    let now = targets_of(&g, spell);
    assert!(now == theirs || now == [theirs[1], theirs[0]], "{now:?}");
    assert_eq!(g.state.shares(&g.state.stack[0]), &[1, 2]);
}

// Glyph of Delusion and Goblin Welder need the same ordered target-availability check as retargeting.
fn has_targets(g: &mut Game, specs: &[TargetSpec]) -> bool {
    let source = put(g, &DEPENDENT_TARGETS, YOU, Zone::hand(YOU));
    crate::targets::slots_satisfiable(&cx(g), &Asker { source, controller: YOU, by: None, asks: Asking::Spell }, specs)
}

#[test]
fn dependent_target_slots_are_available_only_with_a_complete_legal_announcement() {
    let mut g = game();
    assert!(!has_targets(&mut g, &[target(creature), target(creature_controlled_by_first_targets_controller)]));
    put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    assert!(has_targets(&mut g, &[target(creature), target(creature_controlled_by_first_targets_controller)]));
    // A separate target instruction may target the first creature again; "another" cannot.
    assert!(!has_targets(&mut g, &[target(creature), target(another_creature)]));
    put(&mut g, &CREATURE, THEM, Zone::BATTLEFIELD);
    assert!(has_targets(&mut g, &[target(creature), target(another_creature)]));
}

fn other_creature_with_same_controller(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    creature_controlled_by_first_targets_controller(q, asker, t) && !q.chosen_targets().contains(&t)
}

#[test]
fn target_availability_tries_another_first_choice_when_the_first_one_has_no_partner() {
    let mut g = game();
    put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    put(&mut g, &CREATURE, THEM, Zone::BATTLEFIELD);
    assert!(!has_targets(&mut g, &[target(creature), target(other_creature_with_same_controller)]));
    put(&mut g, &CREATURE, THEM, Zone::BATTLEFIELD);
    assert!(has_targets(&mut g, &[target(creature), target(other_creature_with_same_controller)]));
}

// Ward counters "that spell or ability" (CR 702.21a): the very stack item whose target became the warded permanent,
// announced with it or changed to it later (CR 115.7), not whatever else of the same source is on the stack.
static PINGER: CardDef = CardDef {
    name: "Retarget pinger",
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[ability(Cost::NONE, nothing, "Ping target creature").targets(&[target(creature)])],
    ..CardDef::BLANK
};
static WARDED: CardDef = CardDef { name: "Retarget warded creature", abilities: &[intrinsic::ward::<1>("Ward {1}")], ..CREATURE };
fn never(_: &dyn Query, _: ObjectId, _: &Event) -> Option<Fired> {
    None
}
static SPELL_WITH_TRIGGER: CardDef = CardDef {
    name: "Retarget spell with a cast trigger",
    abilities: &[triggered(when(EventMask::SPELL_CAST, never), nothing, "When you cast this spell, nothing happens.").functions_in(ZoneKinds::of(&[ZoneKind::Stack]))],
    ..SPELL
};
fn ward_game() -> Game {
    let table = Box::leak(Box::new(CardTable::new([&CREATURE, &PINGER, &WARDED, &SPELL, &SPELL_WITH_TRIGGER])));
    let mut g = Game::new(table, &Setup { decks: vec![vec![], vec![]], ..Default::default() });
    g.state.frame_push(Frame::new(FrameKind::Resolve { serial: 1 }));
    g
}
fn ping_on_stack(g: &mut Game, source: ObjectId, target: ObjectId) -> u32 {
    g.state.stack_push(stack_item(StackKind::Activated, source, AbilityRef { card: g.cards.id_of(&PINGER), index: 0 }, YOU, &[Target::Object(target)]));
    g.state.stack.last().unwrap().serial
}
/// The ward trigger `warded` has waiting, as the item it is on the stack, resolved as its controller's opponent declines to pay.
fn ward_declined(c: &mut Cx, warded: ObjectId) {
    let t = *c.s().triggers.iter().find(|t| t.source == warded).expect("ward triggers");
    let mut item = stack_item(StackKind::Triggered, t.source, t.ability, t.controller, &[]);
    (item.subject, item.data) = (t.subject, t.data);
    intrinsic::ward_counter(c, &item);
}
fn serials(g: &Game) -> Vec<u32> {
    g.state.stack.iter().map(|i| i.serial).collect()
}

#[test]
fn ward_counters_the_lower_ability_whose_target_was_changed_to_it() {
    let mut g = ward_game();
    let source = put(&mut g, &PINGER, YOU, Zone::BATTLEFIELD);
    let first = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    let warded = put(&mut g, &WARDED, THEM, Zone::BATTLEFIELD);
    // Two pings of one source, both at `first`; the lower one's target is changed to `warded`, its only other choice.
    let lower = ping_on_stack(&mut g, source, first);
    let upper = ping_on_stack(&mut g, source, first);
    let mut c = cx(&mut g);
    ops::change_target(&mut c, Target::Ability(lower), YOU, ops::NewTarget::Any).unwrap();
    assert_eq!(c.s().targets(&c.s().stack[0]), &[Target::Object(warded)]);
    let t = *c.s().triggers.iter().find(|t| t.source == warded).expect("ward triggers on the changed target");
    assert_eq!(t.subject, Target::Ability(lower), "ward names that ability by its serial, not by its source");
    ward_declined(&mut c, warded);
    assert_eq!(serials(&g), vec![upper], "the ability that targeted the warded creature is countered, the other stays");
}

#[test]
fn ward_counters_nothing_once_the_ability_that_targeted_it_has_left_the_stack() {
    let mut g = ward_game();
    let source = put(&mut g, &PINGER, YOU, Zone::BATTLEFIELD);
    let first = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    let warded = put(&mut g, &WARDED, THEM, Zone::BATTLEFIELD);
    let lower = ping_on_stack(&mut g, source, first);
    let upper = ping_on_stack(&mut g, source, first);
    let mut c = cx(&mut g);
    ops::change_target(&mut c, Target::Ability(lower), YOU, ops::NewTarget::Any).unwrap();
    // The changed ability leaves the stack before ward resolves; another of its source's abilities is no stand-in for it.
    c.st().stack_remove(0);
    let item = stack_item(StackKind::Activated, source, AbilityRef { card: c.cards().id_of(&PINGER), index: 0 }, YOU, &[Target::Object(first)]);
    c.st().stack_push(item);
    let newest = c.s().stack.last().unwrap().serial;
    ward_declined(&mut c, warded);
    assert_eq!(serials(&g), vec![upper, newest], "nothing is countered in its place");
}

#[test]
fn ward_counters_the_spell_whose_target_was_changed_to_it_and_not_its_own_ability_above_it() {
    let mut g = ward_game();
    let first = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    let warded = put(&mut g, &WARDED, THEM, Zone::BATTLEFIELD);
    let spell = on_stack(&mut g, &SPELL_WITH_TRIGGER, YOU, first);
    // Its "when you cast this spell" ability, its source the spell itself, waits above it.
    g.state.stack_push(stack_item(StackKind::Triggered, spell, AbilityRef { card: g.cards.id_of(&SPELL_WITH_TRIGGER), index: 0 }, YOU, &[]));
    let trigger = g.state.stack[1].serial;
    let mut c = cx(&mut g);
    ops::change_target(&mut c, Target::Object(spell), YOU, ops::NewTarget::Any).unwrap();
    assert_eq!(c.s().triggers.iter().find(|t| t.source == warded).map(|t| t.subject), Some(Target::Object(spell)));
    ward_declined(&mut c, warded);
    assert_eq!(serials(&g), vec![trigger], "the spell is countered, its ability stays");
}

#[test]
fn ward_counters_the_lower_ability_whose_target_a_spellskite_changed_to_it() {
    // "Change the target of target spell or ability to [this]" (Spellskite, given ward by Lavaspur Boots): the warded
    // permanent becomes a target of the lower of two abilities of one source (CR 115.7, 115.10).
    let mut g = ward_game();
    let source = put(&mut g, &PINGER, YOU, Zone::BATTLEFIELD);
    let first = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    let warded = put(&mut g, &WARDED, THEM, Zone::BATTLEFIELD);
    let lower = ping_on_stack(&mut g, source, first);
    let upper = ping_on_stack(&mut g, source, first);
    let mut c = cx(&mut g);
    ops::change_a_target_to(&mut c, Target::Ability(lower), warded, THEM).unwrap();
    assert_eq!(c.s().targets(&c.s().stack[0]), &[Target::Object(warded)]);
    ward_declined(&mut c, warded);
    assert_eq!(serials(&g), vec![upper], "the ability changed to target it is countered, the other stays");
}

#[test]
fn ward_counters_the_copy_of_an_ability_that_targets_it_and_not_the_original() {
    // A copy put on the stack makes what it targets a target of the copy (CR 707.10, 115.10): ward names the copy, another
    // ability of the same source, and the original it was copied from is not "that ability".
    let mut g = ward_game();
    let source = put(&mut g, &PINGER, YOU, Zone::BATTLEFIELD);
    let warded = put(&mut g, &WARDED, THEM, Zone::BATTLEFIELD);
    let original = ping_on_stack(&mut g, source, warded);
    let mut c = cx(&mut g);
    let copy = ops::copy_ability(&mut c, Target::Ability(original), YOU, false).unwrap().expect("the ability is copied");
    let named: Vec<Target> = c.s().triggers.iter().filter(|t| t.source == warded).map(|t| t.subject).collect();
    assert_eq!(named, vec![Target::Ability(copy)], "ward triggers for the copy, naming it");
    ward_declined(&mut c, warded);
    assert_eq!(serials(&g), vec![original], "the copy is countered, the original stays");
}

fn artifact(q: &dyn Query, _: &Asker, t: Target) -> bool {
    t.object().is_some_and(|id| q.is_on_battlefield(id) && q.chars(id).is(CardType::Artifact))
}
static ARTIFACT_CREATURE: CardDef = CardDef { name: "Retarget artifact creature", types: TypeSet::of(&[CardType::Artifact, CardType::Creature]), ..CREATURE };
static ARTIFACT_AND_CREATURE: CardDef = CardDef { name: "Retarget artifact and creature", types: TypeSet::of(&[CardType::Instant]), spell: spell(&[target(artifact), target(creature)], nothing), ..CardDef::BLANK };

/// A spell with "target artifact" and "target creature", both the same artifact creature, and its targets once they are changed
/// to `to` (CR 115.7a), which is put into `zone`.
fn both_targets_changed_to(to: &'static CardDef, zone: Zone) -> (Vec<Target>, Target, Target) {
    let table = Box::leak(Box::new(CardTable::new([&CREATURE, &ARTIFACT_CREATURE, &ARTIFACT_AND_CREATURE])));
    let mut g = Game::new(table, &Setup { decks: vec![vec![], vec![]], ..Default::default() });
    g.state.frame_push(Frame::new(FrameKind::Resolve { serial: 1 }));
    let first = Target::Object(put(&mut g, &ARTIFACT_CREATURE, THEM, Zone::BATTLEFIELD));
    let to = put(&mut g, to, YOU, zone);
    let spell = put(&mut g, &ARTIFACT_AND_CREATURE, THEM, Zone::STACK);
    let mut item = stack_item(StackKind::Spell, spell, AbilityRef { card: g.cards.id_of(&ARTIFACT_AND_CREATURE), index: u8::MAX }, THEM, &[first, first]);
    item.inline_spec_of[1] = 1;
    g.state.stack_push(item);
    let mut c = cx(&mut g);
    ops::change_target(&mut c, Target::Object(spell), YOU, ops::NewTarget::This(to)).unwrap();
    (c.s().targets(&c.s().stack[0]).to_vec(), first, Target::Object(to))
}

#[test]
fn changing_the_target_to_one_object_changes_every_target_or_none() {
    let (targets, _, to) = both_targets_changed_to(&ARTIFACT_CREATURE, Zone::BATTLEFIELD);
    assert_eq!(targets, [to, to], "both become it, with nothing asked");
    let (targets, first, _) = both_targets_changed_to(&CREATURE, Zone::BATTLEFIELD);
    assert_eq!(targets, [first, first], "it is no artifact, so neither target changes");
    let (targets, first, _) = both_targets_changed_to(&ARTIFACT_CREATURE, Zone::graveyard(YOU));
    assert_eq!(targets, [first, first], "it is not on the battlefield");
}

fn after_empty_slot(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    q.chosen_targets() == [Target::None] && creature(q, asker, t)
}

#[test]
fn target_availability_preserves_empty_optional_slots_and_unannounced_x() {
    let mut g = game();
    put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    assert!(has_targets(&mut g, &[up_to(1, creature), target(after_empty_slot)]));
    // X can be zero; its slot is not a required minimum before X is announced.
    assert!(has_targets(&mut g, &[target(creature).counted(), target(creature)]));
}

/// A copy of `spell` that `YOU` make target `to`: its targets, or None with no copy made.
fn copy_targeting(g: &mut Game, spell: ObjectId, to: Target) -> Option<Vec<Target>> {
    let before = g.state.stack.len();
    let copy = ops::copy_spell_targeting(&mut cx(g), spell, YOU, to).expect("nothing is asked");
    assert_eq!(g.state.stack.len(), before + usize::from(copy.is_some()), "a copy that isn't made is not on the stack");
    assert_eq!(g.state.zone(Zone::STACK).len(), g.state.stack.iter().filter(|i| i.kind == StackKind::Spell).count());
    let item = g.state.stack.iter().find(|i| Some(i.object) == copy)?;
    assert_eq!(item.controller, YOU);
    Some(g.state.targets(item).to_vec())
}

#[test]
fn a_copy_made_to_target_something_targets_it_or_is_not_made() {
    let mut g = game();
    let mine = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    let theirs = put(&mut g, &CREATURE, THEM, Zone::BATTLEFIELD);
    let hexproof = put(&mut g, &HEXPROOF, THEM, Zone::BATTLEFIELD);
    let spell = on_stack(&mut g, &SPELL, YOU, mine);
    assert_eq!(copy_targeting(&mut g, spell, Target::Object(theirs)), Some(vec![Target::Object(theirs)]));
    assert_eq!(copy_targeting(&mut g, spell, Target::Object(mine)), Some(vec![Target::Object(mine)]));
    assert_eq!(copy_targeting(&mut g, spell, Target::Object(hexproof)), None);
    assert_eq!(copy_targeting(&mut g, spell, Target::Player(THEM)), None);
    let original = g.state.stack.iter().find(|i| i.object == spell).unwrap();
    assert_eq!(g.state.targets(original), &[Target::Object(mine)], "the spell copied keeps its target");
}

#[test]
fn a_copy_made_to_target_something_has_it_for_each_of_its_targets() {
    let mut g = game();
    let mine = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    let theirs = put(&mut g, &CREATURE, THEM, Zone::BATTLEFIELD);
    // The second target must be another creature than the first.
    let spell = two_target_spell(&mut g, mine, mine);
    assert_eq!(copy_targeting(&mut g, spell, Target::Object(theirs)), None);
    // Two instances of "target" that can be the same creature: the second is judged with the first already changed.
    let id = put(&mut g, &DEPENDENT_TARGETS, YOU, Zone::STACK);
    let mut item = stack_item(StackKind::Spell, id, AbilityRef { card: g.cards.id_of(&DEPENDENT_TARGETS), index: u8::MAX }, YOU, &[Target::Object(mine), Target::Object(mine)]);
    item.inline_spec_of[1] = 1;
    g.state.stack_push(item);
    assert_eq!(copy_targeting(&mut g, id, Target::Object(theirs)), Some(vec![Target::Object(theirs); 2]));
    // Both targets of one instance of "target" can't be the same creature (CR 115.3).
    let mut item = *g.state.stack.last().unwrap();
    item.inline_spec_of[1] = 0;
    let at = g.state.stack.len() - 1;
    let object = item.object;
    g.state.stack_set(at, item);
    assert_eq!(copy_targeting(&mut g, object, Target::Object(mine)), None);
}

/// CR 707.10, 707.10d: what a spell could target is judged as the spell's own - its controller, its color - and what it
/// targets now is part of it while legal; the copy made for one of them targets it, under the copier, and the original keeps its own.
#[test]
fn a_copy_is_made_for_another_thing_the_spell_could_target() {
    let mut g = game();
    let current = put(&mut g, &CREATURE, THEM, Zone::BATTLEFIELD);
    let other = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    let own_hexproof = put(&mut g, &HEXPROOF, THEM, Zone::BATTLEFIELD);
    put(&mut g, &HEXPROOF, YOU, Zone::BATTLEFIELD);
    put(&mut g, &CREATURE, YOU, Zone::graveyard(YOU));
    let spell = on_stack(&mut g, &SPELL, THEM, current);
    let mut c = cx(&mut g);
    assert_eq!(c.things_it_could_target(Target::Object(spell)), [current, other, own_hexproof].map(Target::Object));
    ops::copy_targeting_each(&mut c, Target::Object(spell), YOU, &[Target::Object(other)]).unwrap();
    let stack = c.s().stack.clone();
    assert_eq!(stack.len(), 2);
    assert_eq!((c.s().targets(&stack[0]), c.s().targets(&stack[1])), (&[Target::Object(current)][..], &[Target::Object(other)][..]));
    assert_eq!((stack[0].controller, stack[1].controller), (THEM, YOU));
    assert_eq!(c.things_it_could_target(Target::Object(current)), [], "a permanent is no spell on the stack");
}

/// A spell whose two slots both target one artifact creature could target only what is legal for both (CR 601.2c), and the
/// copy's two targets are both the new one. An ability's copy is made the same way.
#[test]
fn a_copy_for_another_thing_changes_every_slot() {
    let table = Box::leak(Box::new(CardTable::new([&CREATURE, &ARTIFACT_CREATURE, &ARTIFACT_AND_CREATURE, &COPIER])));
    let mut g = Game::new(table, &Setup { decks: vec![vec![], vec![]], ..Default::default() });
    g.state.frame_push(Frame::new(FrameKind::Resolve { serial: 1 }));
    let first = Target::Object(put(&mut g, &ARTIFACT_CREATURE, THEM, Zone::BATTLEFIELD));
    let second = Target::Object(put(&mut g, &ARTIFACT_CREATURE, THEM, Zone::BATTLEFIELD));
    put(&mut g, &CREATURE, THEM, Zone::BATTLEFIELD);
    let spell = put(&mut g, &ARTIFACT_AND_CREATURE, THEM, Zone::STACK);
    let mut item = stack_item(StackKind::Spell, spell, AbilityRef { card: g.cards.id_of(&ARTIFACT_AND_CREATURE), index: u8::MAX }, THEM, &[first, first]);
    item.inline_spec_of[1] = 1;
    g.state.stack_push(item);
    let mut c = cx(&mut g);
    assert_eq!(c.things_it_could_target(Target::Object(spell)), [first, second], "the creature is no artifact");
    ops::copy_targeting_each(&mut c, Target::Object(spell), YOU, &[second]).unwrap();
    assert_eq!(c.s().targets(&c.s().stack[1]), &[second, second]);

    let source = put(&mut g, &COPIER, YOU, Zone::BATTLEFIELD);
    let ability = AbilityRef { card: g.cards.id_of(&COPIER), index: 0 };
    let serials: Vec<Target> = [None, None, Some(0)]
        .into_iter()
        .scan(Vec::new(), |made: &mut Vec<Target>, named: Option<usize>| {
            let targets: Vec<Target> = named.iter().map(|&n| made[n]).collect();
            g.state.stack_push(stack_item(StackKind::Activated, source, ability, YOU, &targets));
            made.push(Target::Ability(g.state.stack.last().unwrap().serial));
            made.last().copied()
        })
        .collect();
    let mut c = cx(&mut g);
    assert_eq!(c.things_it_could_target(serials[2]), [], "an ability on the stack is neither permanent nor player");
    ops::copy_targeting_each(&mut c, serials[2], YOU, &[first]).unwrap();
    assert_eq!(c.s().stack.len(), 5, "no copy with a creature as the target of \"target ability\"");
    ops::copy_targeting_each(&mut c, serials[2], YOU, &[serials[1]]).unwrap();
    let copy = c.s().stack[5];
    assert_eq!((copy.kind, copy.controller, copy.copied, c.s().targets(&copy)), (StackKind::Activated, YOU, true, &[serials[1]][..]));
}

/// CR 608.2h, 707.10: a spell and an activated ability that have left the stack are judged as they last were on it, and copied so.
#[test]
fn what_has_left_the_stack_could_target_what_it_could_there() {
    let mut g = game();
    let current = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    let other = Target::Object(put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD));
    let spell = on_stack(&mut g, &YOUR_SPELL, YOU, current);
    put(&mut g, &CREATURE, THEM, Zone::BATTLEFIELD);
    g.state.stack_remove(0);
    let mut c = cx(&mut g);
    assert_eq!(c.things_it_could_target(Target::Object(spell)), [Target::Object(current), other], "only a creature of the spell's controller");
    ops::copy_targeting_each(&mut c, Target::Object(spell), YOU, &[other]).unwrap();
    assert_eq!(c.s().targets(&c.s().stack[0]), &[other]);
}

fn you_copy(_: &dyn Query, asker: &Asker, p: &Proposal) -> bool {
    matches!(p, Proposal::SpellCopies(c) if c.copier == asker.controller)
}
fn once_more(_: &dyn Query, _: &Asker, p: &mut Proposal) {
    if let Proposal::SpellCopies(c) = p {
        c.count += 1;
    }
}
static ONE_MORE: CardDef = CardDef {
    name: "Retarget one more copy", types: TypeSet::of(&[CardType::Artifact]),
    replacements: &[replacement(ReplacementKind::SpellCopies, you_copy, once_more, "one more copy")],
    ..CardDef::BLANK
};
/// A game where `YOU` control `staffs` effects that make them copy a spell one more time, `YOU` and `THEM` a creature each and
/// `YOU` a spell with their creature as its target: the game, the spell and the creatures.
fn copying_more(staffs: usize) -> (Game, ObjectId, [Target; 2]) {
    let table = Box::leak(Box::new(CardTable::new([&CREATURE, &HEXPROOF, &SPELL, &COPIER, &ONE_MORE])));
    let mut g = Game::new(table, &Setup { decks: vec![vec![], vec![]], ..Default::default() });
    g.state.frame_push(Frame::new(FrameKind::Resolve { serial: 1 }));
    for _ in 0..staffs {
        put(&mut g, &ONE_MORE, YOU, Zone::BATTLEFIELD);
    }
    let mine = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    let theirs = put(&mut g, &CREATURE, THEM, Zone::BATTLEFIELD);
    let spell = on_stack(&mut g, &SPELL, YOU, mine);
    (g, spell, [Target::Object(mine), Target::Object(theirs)])
}
fn answer(g: &mut Game, answers: Vec<Answer>) {
    g.state.update_frame(0, |f| f.answers.extend(answers.into_iter().map(|a| (Some(YOU), a))));
}
fn targets_of_copies(g: &Game) -> Vec<Target> {
    g.state.stack[1..].iter().map(|item| g.state.targets(item)[0]).collect()
}

/// CR 614.1a, 707.10: an effect that adds a copy adds it once to an instruction however many copies that makes, and each such effect
/// adds its own, for its own player's copies alone.
#[test]
fn an_instruction_to_copy_a_spell_makes_one_more_copy_for_each_effect() {
    for (staffs, times, copier, made) in [(1, 1, YOU, 2), (1, 2, YOU, 3), (2, 2, YOU, 4), (1, 0, YOU, 0), (1, 2, THEM, 2), (0, 2, YOU, 2)] {
        let (mut g, spell, [mine, _]) = copying_more(staffs);
        // Each copy keeps the target it copied.
        g.state.update_frame(0, |f| f.answers.extend(vec![(Some(copier), Answer::Targets(vec![])); made]));
        let copies = ops::copy_spell_times(&mut cx(&mut g), spell, copier, true, times).unwrap();
        assert_eq!(copies, g.state.stack[1..].iter().map(|i| i.object).collect::<Vec<_>>());
        assert_eq!(targets_of_copies(&g), vec![mine; made], "{staffs} effects, {times} times by {copier:?}");
        let told = g.log.iter().filter(|r| matches!(r.event, Event::Copied { original, .. } if original == spell)).count();
        assert_eq!(told, made, "each copy is made on the stack, one by one");
    }
}

/// The additional copy may have new targets where the others may not, and is put before, among or after them (Twinning Staff's
/// rulings).
#[test]
fn the_additional_copy_has_its_own_targets_and_its_own_place() {
    for before in 0..=2 {
        let (mut g, spell, [mine, theirs]) = copying_more(1);
        let _ = ops::copy_spell_times(&mut cx(&mut g), spell, YOU, false, 2);
        let request = g.state.agenda[0].pending.as_ref().expect("the copier places it");
        assert!(matches!(request.kind, RequestKind::ChooseNumber { least: 0, most: 2, .. }), "{:?}", request.kind);

        let (mut g, spell, _) = copying_more(1);
        answer(&mut g, vec![Answer::Announce(before), Answer::Targets(vec![theirs])]);
        ops::copy_spell_times(&mut cx(&mut g), spell, YOU, false, 2).unwrap();
        let mut expected = vec![mine; 2];
        expected.insert(before as usize, theirs);
        assert_eq!(targets_of_copies(&g), expected);
    }
}

/// One instruction that copies several spells: an effect that adds a copy adds one of each spell, and the copies are put onto the stack in any
/// order the copier says, one spell's among the other's (Finale of Promise's ruling). Nothing is asked once one spell's are left, nor
/// where nothing is copied.
#[test]
fn the_copies_of_several_spells_go_on_the_stack_in_any_order() {
    let (mut g, first, [mine, theirs]) = copying_more(1);
    let Target::Object(creature) = theirs else { unreachable!() };
    let second = on_stack(&mut g, &SPELL, YOU, creature);
    let next = |spell| Answer::Targets(vec![Target::Object(spell)]);
    let _ = ops::copy_spells_times(&mut cx(&mut g), &[first, second], YOU, true, 1);
    let request = g.state.agenda[0].pending.as_ref().expect("the copier orders them");
    assert!(matches!(&request.kind, RequestKind::ChooseTarget { candidates, .. } if candidates[..] == [Target::Object(first), Target::Object(second)]), "{:?}", request.kind);
    assert_eq!(g.state.stack.len(), 2, "no copy is made before the order is known");

    let (mut g, first, _) = copying_more(1);
    let second = on_stack(&mut g, &SPELL, YOU, creature);
    let mut answers = vec![next(second), next(first), next(second)];
    answers.extend(vec![Answer::Targets(vec![]); 4]);
    answer(&mut g, answers);
    let copies = ops::copy_spells_times(&mut cx(&mut g), &[first, second], YOU, true, 1).unwrap();
    assert_eq!(copies, g.state.stack[2..].iter().map(|i| i.object).collect::<Vec<_>>());
    assert_eq!(targets_of_copies(&g)[1..], [theirs, mine, theirs, mine]);

    let (mut g, first, _) = copying_more(1);
    let second = on_stack(&mut g, &SPELL, YOU, creature);
    assert!(ops::copy_spells_times(&mut cx(&mut g), &[first, second], YOU, true, 0).unwrap().is_empty());
}

/// A copy that couldn't target what it must isn't made, and an instruction that would make none makes no additional one. A copy
/// of an ability is no copy of a spell.
#[test]
fn no_additional_copy_without_a_copy_of_a_spell() {
    let (mut g, spell, [mine, theirs]) = copying_more(1);
    let hexproof = Target::Object(put(&mut g, &HEXPROOF, THEM, Zone::BATTLEFIELD));
    ops::copy_targeting_each(&mut cx(&mut g), Target::Object(spell), YOU, &[hexproof]).unwrap();
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.state.zone(Zone::STACK).len(), 1);
    answer(&mut g, vec![Answer::Announce(1), Answer::Targets(vec![])]);
    ops::copy_targeting_each(&mut cx(&mut g), Target::Object(spell), YOU, &[hexproof, theirs]).unwrap();
    assert_eq!(targets_of_copies(&g), [theirs, mine], "one of the two, and the additional copy above it");

    let (mut g, _, _) = copying_more(1);
    let source = put(&mut g, &COPIER, YOU, Zone::BATTLEFIELD);
    let ability = AbilityRef { card: g.cards.id_of(&COPIER), index: 0 };
    g.state.stack_push(stack_item(StackKind::Activated, source, ability, YOU, &[]));
    let serial = g.state.stack[1].serial;
    ops::copy_ability(&mut cx(&mut g), Target::Ability(serial), YOU, false).unwrap();
    assert_eq!(g.state.stack.len(), 3);
}

/// "Have the value of X become 5" (CR 107.3): of a spell, its object and its stack item; of an ability, its item, its source's own X left
/// alone. What it was announced with - the X its targets were counted by, the targets - stays. One off the stack is left alone.
#[test]
fn setting_x_changes_the_spell_or_ability_named_and_nothing_it_was_announced_with() {
    let (mut g, spell, [mine, _]) = copying_more(0);
    let mut item = g.state.stack[0];
    (item.x, item.counted) = (7, 7);
    g.state.stack_set(0, item);
    g.state.update_obj(spell, |o| o.x = 7);
    let source = put(&mut g, &COPIER, YOU, Zone::BATTLEFIELD);
    g.state.update_obj(source, |o| o.x = 2);
    let ability = AbilityRef { card: g.cards.id_of(&COPIER), index: 0 };
    g.state.stack_push(stack_item(StackKind::Activated, source, ability, YOU, &[]));
    let of = Target::Ability(g.state.stack[1].serial);

    ops::set_x(&mut cx(&mut g), Target::Object(spell), 5);
    assert_eq!((g.state.obj(spell).x, g.state.stack[0].x, g.state.stack[0].counted), (5, 5, 7));
    assert_eq!(g.state.targets(&g.state.stack[0]), &[mine]);
    assert_eq!(g.state.stack[1].x, 0, "the ability is another object");

    ops::set_x(&mut cx(&mut g), of, 5);
    assert_eq!((g.state.stack[1].x, g.state.obj(source).x), (5, 2));
    ops::copy_ability(&mut cx(&mut g), of, YOU, false).unwrap();
    assert_eq!(g.state.stack[2].x, 5, "a copy made later has it (CR 707.10)");

    let elsewhere = put(&mut g, &SPELL, YOU, Zone::graveyard(YOU));
    ops::set_x(&mut cx(&mut g), Target::Object(elsewhere), 5);
    assert_eq!(g.state.obj(elsewhere).x, 0);
}

/// "Double the value of X" (CR 107.3): the spell on the stack, and so a copy made of it later, has twice the X; one that has left
/// the stack is left alone.
#[test]
fn doubling_x_changes_the_spell_on_the_stack_and_what_copies_it() {
    let (mut g, spell, _) = copying_more(0);
    ops::double_x(&mut cx(&mut g), spell);
    assert_eq!((g.state.obj(spell).x, g.state.stack[0].x), (0, 0), "twice nothing");
    let mut item = g.state.stack[0];
    item.x = 3;
    g.state.stack_set(0, item);
    g.state.update_obj(spell, |o| o.x = 3);
    for x in [6, 12] {
        ops::double_x(&mut cx(&mut g), spell);
        assert_eq!((g.state.obj(spell).x, g.state.stack[0].x), (x, x));
    }
    ops::copy_spell_times(&mut cx(&mut g), spell, YOU, false, 1).unwrap();
    assert_eq!((g.state.obj(g.state.stack[1].object).x, g.state.stack[1].x), (12, 12));
    let elsewhere = put(&mut g, &SPELL, YOU, Zone::graveyard(YOU));
    ops::double_x(&mut cx(&mut g), elsewhere);
    assert_eq!(g.state.obj(elsewhere).x, 0);
}

/// "Whenever a player chooses one or more targets."
static CHOICE_WATCHER: CardDef = CardDef {
    name: "Retarget choice watcher", types: TypeSet::of(&[CardType::Enchantment]),
    abilities: &[triggered(when_asked(EventMask::TARGETS_CHOSEN, |_, _, _| Fired::PLAIN), nothing, "Whenever a player chooses one or more targets, nothing.")],
    ..CardDef::BLANK
};

/// How often a player chose targets, and how often something became a target.
fn choices_and_targetings(g: &Game) -> (usize, usize) {
    let of = |kind: EventMask| g.log.iter().filter(|r| EventMask::of(&r.event) == kind).count();
    (of(EventMask::TARGETS_CHOSEN), of(EventMask::BECAME_TARGET))
}

/// A copy's target becomes a target (CR 707.10c), but its player chose it only if they chose it anew, and an effect that changes a target to
/// one it names (CR 115.7) has no one choose it.
#[test]
fn a_target_kept_by_a_copy_or_named_by_an_effect_was_not_chosen() {
    for anew in [false, true] {
        let mut g = game();
        put(&mut g, &CHOICE_WATCHER, YOU, Zone::BATTLEFIELD);
        let kept = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
        let other = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
        let original = on_stack(&mut g, &SPELL, YOU, kept);
        let answer = if anew { vec![Target::Object(other)] } else { vec![] };
        g.state.update_frame(0, |f| f.answers.push((Some(THEM), Answer::Targets(answer))));
        ops::copy_spell(&mut cx(&mut g), original, THEM, true).unwrap();
        assert_eq!(choices_and_targetings(&g), (usize::from(anew), 1), "chosen anew: {anew}");
    }

    let mut g = game();
    put(&mut g, &CHOICE_WATCHER, YOU, Zone::BATTLEFIELD);
    let first = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    let named = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
    let spell = on_stack(&mut g, &SPELL, YOU, first);
    ops::change_a_target_to(&mut cx(&mut g), Target::Object(spell), named, THEM).unwrap();
    assert_eq!(choices_and_targetings(&g), (0, 1), "the effect named it");
}

/// Two targets changed each to the other (CR 115.7d) are chosen by the player, of the spell and of a copy of it, though for the spell
/// nothing becomes a target that wasn't one. Nothing is recorded of it while no ability in the game could trigger on it.
#[test]
fn swapping_two_targets_is_choosing_targets() {
    for (watched, copy) in [(true, false), (true, true), (false, false)] {
        let mut g = game();
        if watched {
            put(&mut g, &CHOICE_WATCHER, YOU, Zone::BATTLEFIELD);
        }
        let first = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
        let second = put(&mut g, &CREATURE, YOU, Zone::BATTLEFIELD);
        let spell = two_target_spell(&mut g, first, second);
        for new in [second, first] {
            g.state.update_frame(0, |f| f.answers.push((Some(THEM), Answer::Targets(vec![Target::Object(new)]))));
        }
        if copy {
            ops::copy_spell(&mut cx(&mut g), spell, THEM, true).unwrap();
        } else {
            ops::choose_new_targets(&mut cx(&mut g), Target::Object(spell), THEM).unwrap();
        }
        assert_eq!(g.state.targets(g.state.stack.last().unwrap()), &[Target::Object(second), Target::Object(first)]);
        assert_eq!(choices_and_targetings(&g), (usize::from(watched), if copy { 2 } else { 0 }), "a copy: {copy}");
    }
}
