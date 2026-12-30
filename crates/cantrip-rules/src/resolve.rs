//! Resolving the top of the stack (CR 608), and countering (CR 701.6).

use std::borrow::Cow;

use cantrip_api::*;

use crate::layers::{self, live};
use crate::permissions::{spell_alternatives_of, still_gives_alternative};
use crate::{Cx, Flow, R, Stop, ops};

/// The card a spell on the stack was cast as: its Adventure's or Omen's while it is cast as one (CR 716.3b, 721.3b), a
/// double-faced spell's face that is up (CR 712.6b, 712.6e), a bestowed one's Aura (CR 702.103b).
fn face(cards: &CardTable, state: &GameState, spell: ObjectId) -> CardId {
    cards.cast_as(state.obj(spell))
}

/// The delayed abilities the static abilities of the permanent spell `item` create as the permanent it becomes is put onto
/// the battlefield (CR 608.3g): "if this spell's dash cost was paid, return the permanent this spell becomes to its owner's
/// hand at the beginning of the next end step", blitz's sacrifice, warp's exile (CR 702.109a, 702.152a, 702.185a). Called once
/// that permanent - the card's, or the token a copy of the spell becomes (CR 608.3f, 707.10f) - is on the battlefield, so a
/// spell that never resolves (countered, CR 701.6a) or whose permanent never enters (an Aura that can't enchant what it
/// targeted, CR 303.4i; one a static ability keeps out, CR 608.3e; a replacement that puts it elsewhere, CR 614.6) creates
/// none (CR 603.7a). Their source is the spell and their controller the
/// player who controlled it as it resolved (CR 603.7d), whoever cast it and whoever controls the permanent; they are about the
/// permanent it became, which `Obj::became` follows from the spell, and only that object (CR 400.7, 603.7c).
///
/// Which: the card's own for the way its alternative cost was paid by (`CardDef::end_step_riders`, by the `cast_way` the spell
/// carries - a copy has the original's, CR 707.10), or the one a way a permanent gave it leaves (`GrantedWay::end_step_rider`,
/// Tannuk, Steadfast Second's warp), named by the cast's record (`Cast::by`). That way is the card's by an effect, kept by the
/// spell the card became (CR 400.7g); a copy has only the copiable values (CR 707.2), which are the printed text and not what
/// effects grant, and was not cast, so it has none of it. And `kept`, that of an alternative cost a permanent gave it
/// (`kept_end_step_rider`).
fn end_step_riders(cx: &mut Cx, item: &StackItem, kept: Option<AbilityRef>) {
    let spell = item.object;
    let face = face(cx.cards(), cx.s(), spell);
    let way = cx.s().obj(spell).cast_way;
    // The card's own ways are numbered from 1 (`ways[n - 1]`); a spell cast for its mana cost, or by a way a permanent gave
    // it, has none of them.
    let own = cx.card(face).end_step_riders.iter().filter(move |&&(rider_way, _)| rider_way == way).map(move |&(_, n)| AbilityRef::delayed(face, n));
    // A spell that was cast, and not a copy (`StackItem::cast_known`, CR 707.10): a copy has no `Cast` record, so this spares
    // it a search of the whole history that would find nothing.
    let given = if item.cast_known != u32::MAX { granted_end_step_rider(cx, spell) } else { None };
    for ability in given.into_iter().chain(kept).chain(own) {
        let since = cx.g.log.len() as u32;
        cx.st().delayed_push(cantrip_state::Delayed { chosen: None,
            when: DelayedWhen::Step { step: Step::End, on_turn_of: None },
            source: spell,
            controller: item.controller,
            ability,
            subject: Target::Object(spell),
            members: cantrip_state::Span::default(),
            since,
            acquired: Acquired::OWN,
            words: None,
            unless: None,
        });
    }
}

/// The delayed ability the way a permanent gave the spell `spell` was cast by leaves behind (`GrantedWay::end_step_rider`):
/// that way is the grant its `Cast` record names, a way of the granting card's (`GrantedWay`, given as it is or lasting). None
/// for a spell cast by no such way.
fn granted_end_step_rider(cx: &Cx, spell: ObjectId) -> Option<AbilityRef> {
    let cast = cx.history().all().iter().rev().find_map(|r| match &r.event {
        Event::Cast(c) if c.spell == spell => Some(*c),
        _ => None,
    })?;
    let grant = cast.granted_by()?;
    let card = cx.cards().get(grant.ability.card);
    let way = match grant.ability.as_lasting_way() {
        Some(k) => card.lasting_ways.get(k),
        None => card.permanent_way(grant.ability),
    }?;
    way.end_step_rider.map(|n| AbilityRef::delayed(grant.ability.card, n))
}

/// The delayed ability the spell `item`, about to resolve, leaves for the alternative cost another object gave it and that it was
/// cast for (`SpellAlternative::end_step_rider`: the blitz Henzie "Toolbox" Torre gives): the static ability that makes it is one the
/// spell has only while what gave it still does (CR 611.3a-b), so none once that is gone. None for a copy, which nothing gave it
/// to and which has no `Cast` record. Asked before the permanent enters, of the spell on the stack (CR 608.3g).
fn kept_end_step_rider(cx: &Cx, item: &StackItem) -> Option<AbilityRef> {
    let spell = item.object;
    if item.cast_known == u32::MAX || !spell_alternatives_of(cx.cards(), cx.s(), &cx.g.log).iter().any(|a| a.what.end_step_rider.is_some()) {
        return None;
    }
    let history = cx.history();
    let caster = history.all().iter().rev().find_map(|r| match &r.event {
        Event::Cast(c) if c.spell == spell => Some(c.player),
        _ => None,
    })?;
    let (by, instance) = history.all().iter().rev().find_map(|r| match r.event {
        Event::PaidAlternative { spell: paid, by } if paid == spell => Some((by, history.instance_of(r))),
        _ => None,
    })?;
    let given = still_gives_alternative(cx, by, instance, caster, spell)?;
    given.what.end_step_rider.map(|n| AbilityRef::delayed(by.ability.card, n))
}

fn target_specs(cards: &CardTable, state: &GameState, item: &StackItem) -> &'static [TargetSpec] {
    match item.kind {
        // The text of a card spliced onto it, as it is carried out (`run_spliced`).
        StackKind::Spell if item.way == WAY_SPLICED => cards.get(item.ability.card).spell_targets(),
        // CR 702.96b: an overloaded spell says "each" for "target", and has no targets.
        StackKind::Spell if item.way == WAY_OVERLOAD => &[],
        StackKind::Spell => {
            let def = cards.get(face(cards, state, item.object));
            // A fused split spell's (CR 702.102b), and as it resolves each half's own, on the view of the item that half's
            // instructions are followed with (`run_fused`).
            match (def.split, item.way) {
                (Some((left, _)), WAY_SPLIT_LEFT) if def.fuse => left.spell_targets(),
                (Some((_, right)), WAY_SPLIT_RIGHT) if def.fuse => right.spell_targets(),
                // With the land its awaken cost adds (CR 702.113b), or those its cleave cost leaves its text (CR 702.148a).
                _ => cards.spell_targets_by_way(state.obj(item.object).card, def, item.way),
            }
        }
        _ => match cards.ability(item.ability) {
            AbilityDef::Activated(a) => a.targets,
            AbilityDef::Triggered(t) => t.targets,
            AbilityDef::Static(_) | AbilityDef::PlayRule(_) | AbilityDef::RegenerationBan(_) | AbilityDef::GameEnd(_) | AbilityDef::CostChange(_) | AbilityDef::BlockAllowance(_) | AbilityDef::BandsWithOthers(_) | AbilityDef::Absorb(_) | AbilityDef::ExileOnLeave(_) | AbilityDef::EntersWith(_) | AbilityDef::TriggersAgain(_) | AbilityDef::GrantedWay(_) | AbilityDef::Replacement(_) | AbilityDef::Prevention(_) | AbilityDef::PayWith(_) => &[],
        },
    }
}

/// The modes an item on the stack was put there with (CR 700.2), if it is modal.
pub fn modal_of(cards: &CardTable, state: &GameState, item: &StackItem) -> Option<&'static ModalDef> {
    match item.kind {
        StackKind::Spell if item.way == WAY_SPLICED => cards.get(item.ability.card).modal,
        StackKind::Spell => cards.get(face(cards, state, item.object)).modal,
        StackKind::Activated => match cards.ability(item.ability) {
            AbilityDef::Activated(a) => a.modal,
            AbilityDef::Triggered(_) | AbilityDef::Static(_) | AbilityDef::PlayRule(_) | AbilityDef::RegenerationBan(_) | AbilityDef::GameEnd(_) | AbilityDef::CostChange(_) | AbilityDef::BlockAllowance(_) | AbilityDef::BandsWithOthers(_) | AbilityDef::Absorb(_) | AbilityDef::ExileOnLeave(_) | AbilityDef::EntersWith(_) | AbilityDef::TriggersAgain(_) | AbilityDef::GrantedWay(_) | AbilityDef::Replacement(_) | AbilityDef::Prevention(_) | AbilityDef::PayWith(_) => None,
        },
        StackKind::Triggered => match cards.ability(item.ability) {
            AbilityDef::Triggered(t) => t.modal,
            AbilityDef::Activated(_) | AbilityDef::Static(_) | AbilityDef::PlayRule(_) | AbilityDef::RegenerationBan(_) | AbilityDef::GameEnd(_) | AbilityDef::CostChange(_) | AbilityDef::BlockAllowance(_) | AbilityDef::BandsWithOthers(_) | AbilityDef::Absorb(_) | AbilityDef::ExileOnLeave(_) | AbilityDef::EntersWith(_) | AbilityDef::TriggersAgain(_) | AbilityDef::GrantedWay(_) | AbilityDef::Replacement(_) | AbilityDef::Prevention(_) | AbilityDef::PayWith(_) => None,
        },
    }
}

/// The players a spec that is for each of some players (`TargetSpec::is_for_each`) is for, `controller` controlling the spell or
/// ability, in the order of their slots: each seat but the controller's, in seat order, after the controller's where it is for each
/// player. A player who has left keeps their seat, so the others keep their places.
pub(crate) fn players_for_each(state: &GameState, spec: &TargetSpec, controller: PlayerId) -> impl Iterator<Item = PlayerId> + use<> {
    let you = (spec.max == TargetSpec::EACH_PLAYER).then_some(controller);
    you.into_iter().chain(state.seats().filter(move |&p| p != controller))
}

/// The slots a list of target specs stands for, for a spell or ability controlled by `controller` (CR 601.2c): one each,
/// except that one for each opponent or player is a slot of at most one target for each of them (`players_for_each`), each with the
/// player it is for (`players_slot`).
/// Each slot also says the index of the spec it comes from, which is what a target chosen for it records
/// (`StackItem::spec_of`).
pub(crate) fn expand_specs(state: &GameState, controller: PlayerId, specs: &[TargetSpec]) -> Vec<(TargetSpec, Option<PlayerId>, u8)> {
    let mut out = Vec::with_capacity(specs.len());
    for (i, spec) in specs.iter().enumerate() {
        if spec.is_for_each() {
            out.extend(players_for_each(state, spec, controller).map(|p| (players_slot(state, spec, p), Some(p), i as u8)));
        } else {
            out.push((*spec, None, i as u8));
        }
    }
    out
}

/// The slot a spec for each opponent or player is for `player` (CR 601.2c): one target, which must be chosen when the spec's `min` is 1
/// ("for each opponent, choose target permanent that player controls") and may be left out when it is 0 ("up to one target"). A player who
/// has left the game has nothing to choose from and is not one of them (CR 800.4a), so nothing need be chosen for them.
pub(crate) fn players_slot(state: &GameState, spec: &TargetSpec, player: PlayerId) -> TargetSpec {
    TargetSpec { min: if state.in_game(player) { spec.min } else { 0 }, max: 1, ..*spec }
}

/// The player each target of `item`, whose targets its controller has just chosen, was chosen for (CR 601.2c, 603.3d): the nth target
/// of a spec for each opponent or player is the nth of them's (`expand_specs`). Only here is it worked out from who controls the item;
/// from then on it is what the item recorded (`StackItem::slot_players`), whoever controls it or a copy of it.
pub(crate) fn slot_players_as_chosen(cards: &CardTable, state: &GameState, item: &StackItem) -> Vec<Option<PlayerId>> {
    if item.target_count == 0 {
        return Vec::new();
    }
    let mut specs = own_specs(cards, state, item);
    with_spliced(cards, state, item, &mut specs);
    if !specs.iter().any(TargetSpec::is_for_each) {
        return Vec::new();
    }
    let for_player = |slot: usize| {
        let at = state.spec(item, slot) as usize;
        let spec = specs.get(at).filter(|spec| spec.is_for_each())?;
        players_for_each(state, spec, item.controller).nth(slot - state.spec_targets(item, at).start)
    };
    (0..item.target_count as usize).map(for_player).collect()
}

/// The spec target `slot` of an item was chosen for, out of `specs` (CR 601.2c): the one it recorded (`StackItem::spec_of`),
/// wherever in the list a slot of several targets stands. A target of a spec for each opponent or player is the slot of the player it
/// was chosen for (`StackItem::slot_players`), and of none where that player is no longer one of them: for its controller, one chosen for an
/// opponent of whoever controlled it then (CR 109.5, 608.2b; Commandeer's ruling).
fn recorded_spec(state: &GameState, item: &StackItem, specs: &[TargetSpec], slot: usize) -> Option<(TargetSpec, Option<PlayerId>)> {
    let at = state.spec(item, slot) as usize;
    let spec = specs.get(at)?;
    // "Of an opponent's choice" (CR 601.7a, 602.3a): the slot is the opponent's who chose its targets.
    if spec.opponent_chooses {
        return Some((*spec, item.opponent_choosing));
    }
    if !spec.is_for_each() {
        return Some((*spec, None));
    }
    let player = state.slot_player(item, slot).filter(|&p| players_for_each(state, spec, item.controller).any(|other| other == p))?;
    Some((players_slot(state, spec, player), Some(player)))
}

/// The specs of an item's own targets, before those of any text spliced onto it (CR 601.2c): the printed ones or, for a modal
/// item, those of its chosen modes in printed order (CR 700.2c).
pub(crate) fn own_specs(cards: &CardTable, state: &GameState, item: &StackItem) -> Cow<'static, [TargetSpec]> {
    match modal_of(cards, state, item) {
        Some(modal) => Cow::Owned(crate::targets::mode_specs(modal, item.modes)),
        None => Cow::Borrowed(target_specs(cards, state, item)),
    }
}

/// How the first target slot of `item`, a spell or an activated ability, divides a total among its targets as they are chosen (CR
/// 601.2d, `targets::announce_divided`), if it does. The slots of a modal one's modes divide none.
pub(crate) fn divide_of(cards: &CardTable, state: &GameState, item: &StackItem) -> Option<Divide> {
    if modal_of(cards, state, item).is_some() {
        None
    } else if item.kind == StackKind::Spell {
        cards.get(face(cards, state, item.object)).divide
    } else if let AbilityDef::Activated(ability) = cards.ability(item.ability) {
        ability.divide
    } else {
        None
    }
}

/// `specs`, a spell's own, followed by those of the cards spliced onto it, in the order they were spliced (CR 702.47d, 601.2c):
/// numbered on from the spell's own, as `StackItem::spec_of` records them.
fn with_spliced(cards: &CardTable, state: &GameState, item: &StackItem, specs: &mut Cow<'static, [TargetSpec]>) {
    if item.kind == StackKind::Spell && item.data[0] > 0 {
        for card in spliced(state, item) {
            specs.to_mut().extend_from_slice(cards.get(card).spell_targets());
        }
    }
}

/// The spec of an item's target `slot`, and the player the slot is for if it is one for each opponent or player: the slot the
/// target was chosen for (`recorded_spec`), among the item's own (`own_specs`) and those of the text spliced onto it. None for a target
/// chosen for a player its slots are no longer for, which is illegal.
pub(crate) fn slot_spec(cards: &CardTable, state: &GameState, item: &StackItem, slot: usize) -> Option<(TargetSpec, Option<PlayerId>)> {
    let mut specs = own_specs(cards, state, item);
    if state.spec(item, slot) as usize >= specs.len() {
        with_spliced(cards, state, item, &mut specs);
    }
    let (spec, opponent) = recorded_spec(state, item, &specs, slot)?;
    Some((spec, opponent.or_else(|| modes_opponent(cards, state, item))))
}

/// The spec for each opponent or player that target `slot` of `item` was chosen for, as it is printed, if it is one.
pub(crate) fn for_each_spec(cards: &CardTable, state: &GameState, item: &StackItem, slot: usize) -> Option<TargetSpec> {
    let at = state.spec(item, slot) as usize;
    let mut specs = own_specs(cards, state, item);
    if at >= specs.len() {
        with_spliced(cards, state, item, &mut specs);
    }
    specs.get(at).filter(|spec| spec.is_for_each()).copied()
}

/// The opponent who chose the modes of a modal item (CR 700.2e, `ModalDef::opponent_chooses`): "that player" of its modes, whom
/// every target slot of theirs that is no other opponent's asks about.
pub(crate) fn modes_opponent(cards: &CardTable, state: &GameState, item: &StackItem) -> Option<PlayerId> {
    item.opponent_choosing.filter(|_| modal_of(cards, state, item).is_some_and(|modal| modal.opponent_chooses))
}

/// The cards spliced onto a spell (CR 702.47a-c), in the order they were spliced, any number of them: the first
/// `data[0]` objects its announcement chose (`StackItem::members`), as they were in the hand. A copy of the spell has the
/// same (CR 707.10c). None for an ability.
pub(crate) fn spliced(state: &GameState, item: &StackItem) -> Vec<CardId> {
    if item.kind != StackKind::Spell {
        return Vec::new();
    }
    let members = state.members(item.members);
    members[..(item.data[0] as usize).min(members.len())].iter().map(|&o| state.obj(o).card).collect()
}

/// The part of `item` that is the text whose target specs are `specs` of the item's (`StackItem::spec_of`): the item with that
/// text's targets only, in slot 0 onward, each recorded for that text's own spec, with its share of a divided total (CR 601.2d).
/// A mode, a half of a fused spell and the text of a spliced card are each carried out with their own part.
fn part(cx: &mut Cx, item: &StackItem, specs: std::ops::Range<usize>) -> StackItem {
    let of = cx.s().spec_of(item);
    // Targets stand in the order of their specs.
    let from = of.iter().take_while(|&&s| (s as usize) < specs.start).count();
    let to = from + of[from..].iter().take_while(|&&s| (s as usize) < specs.end).count();
    let of: Vec<u8> = of[from..to].iter().map(|&s| s - specs.start as u8).collect();
    let targets = cx.s().targets(item)[from..to].to_vec();
    // Shares are kept only where a divided total was announced.
    let shares = cx.s().shares(item);
    let shares = if shares.is_empty() { Vec::new() } else { shares[from..to].to_vec() };
    let players = cx.s().slot_players(item);
    let mut sub = *item;
    cx.st().set_item_targets(&mut sub, &targets, &of, &shares);
    cx.st().set_slot_players(&mut sub, players.get(from..to).unwrap_or(&[]));
    // They were checked with the rest of the item's, once (CR 608.2b).
    sub.target_check = item.target_check.starting_at(from);
    sub
}

/// Runs the chosen modes of a modal item in printed order (CR 608.2c), each as if it were a spell of its own with
/// its own targets in slot 0 onward. A mode whose targets have all become illegal is still carried out, as long as the
/// item resolves for another mode's legal target: only the parts of it that would act on an illegal target are not
/// done, and its other instructions are (CR 608.2b; the rulings on the Commands and on escalate), so each mode's effect
/// checks its own targets (`targets::object`, `Game::target_legal`).
pub fn run_modes(cx: &mut Cx, item: &StackItem, modal: &ModalDef) -> Result<(), Suspend> {
    let mut spec_at = 0usize;
    for (i, mode) in modal.modes.iter().enumerate() {
        // A mode chosen more than once is that many instances in sequence, each with targets of its own (CR 700.2d).
        for _ in 0..modal.times(item.modes, i) {
            let ends = spec_at + mode.targets.len();
            let mut sub = part(cx, item, spec_at..ends);
            sub.modes = modal.once(i);
            spec_at = ends;
            // Each mode's instructions follow the last mode's (CR 608.2c), which the state triggers have seen done.
            cx.judge_if_due();
            (mode.effect)(cx, &sub)?;
        }
    }
    // An instruction printed ahead of the modes that they share is done once, after them, to all their targets (CR 700.2).
    if let Some(shared) = modal.shared {
        cx.judge_if_due();
        shared(cx, item)?;
    }
    Ok(())
}

/// Follows a fused split spell's instructions (CR 702.102d): the left half's, then the right half's, each on a view of the
/// item that is that half cast alone - its own text (`StackItem::ability`), and its own targets in slot 0 onward, read by
/// its own specs (`target_specs`, the item's way naming the half). A half whose target has become illegal does nothing to
/// it, as for any spell (CR 608.2b, the ruling: "an illegal target can't perform any actions or have any actions performed
/// on it").
fn run_fused(cx: &mut Cx, item: &StackItem, left: &'static CardDef, right: &'static CardDef) -> Result<(), Suspend> {
    let split = left.spell_targets().len();
    for (way, half, specs) in [(WAY_SPLIT_LEFT, left, 0..split), (WAY_SPLIT_RIGHT, right, split..split + right.spell_targets().len())] {
        let Some(spell) = half.spell else { continue };
        let mut sub = part(cx, item, specs);
        sub.way = way;
        // The right half's instructions follow the left half's (CR 608.2c), which the state triggers have seen done.
        cx.judge_if_due();
        // Its text is the half's, as for the half cast alone: what it makes by a place in its card's lists (a delayed ability, a
        // replacement, a lasting rule) is in the half's lists, and the whole split card's are empty.
        sub.ability.card = cx.card_id(half);
        (spell.effect)(cx, &sub)?;
    }
    Ok(())
}

/// `item`, a spell, without the cards spliced onto it: the objects its costs chose stay its own (`Query::cost_objects`).
fn without_spliced(item: &StackItem) -> StackItem {
    let cards = item.data[0].min(item.members.len);
    StackItem { data: [0, item.data[1]], members: cantrip_state::Span { start: item.members.start + cards, len: item.members.len - cards }, ..*item }
}

/// Follows the instructions of the cards spliced onto a spell (CR 702.47a-b): each card's text in the order they were spliced,
/// on a view of the item that is that text alone - its own targets in slot 0 onward, read by its own specs (`target_specs`,
/// the item's way saying so), so a second card of the same name acts on the targets chosen for it. `StackItem::ability` names
/// the card, whose granted effects and delayed abilities the text means; the object, and so the source of its damage, stays the
/// spell on the stack (CR 702.47c). A text whose target has become illegal does nothing to it (CR 608.2b).
fn run_spliced(cx: &mut Cx, item: &StackItem) -> Result<(), Suspend> {
    let mut spec_at = own_specs(cx.cards(), cx.s(), item).len();
    for card in spliced(cx.s(), item) {
        let Some(spell) = cx.card(card).spell else { continue };
        let ends = spec_at + spell.targets.len();
        let mut sub = without_spliced(&part(cx, item, spec_at..ends));
        sub.way = WAY_SPLICED;
        sub.ability.card = card;
        spec_at = ends;
        // Its instructions follow those before it (CR 608.2c), which the state triggers have seen done.
        cx.judge_if_due();
        (spell.effect)(cx, &sub)?;
    }
    Ok(())
}

/// The ability `item` is, as its targets are judged (`Asker::targeting`): none for a spell, which is its own object.
pub(crate) fn item_instance(item: &StackItem) -> Option<AbilityInstance> {
    (item.kind != StackKind::Spell).then(|| item.asked())
}

/// The asker `item`'s targets are changed or chosen anew with (CR 115.7, 707.10c): `Query::item_asker`, which names the
/// spell or the ability it is.
pub(crate) fn item_targeting_asker(q: &dyn Query, item: &StackItem) -> Asker {
    q.item_asker(item, item.controller)
}

/// Whether an item's instructions may act on its target `slot` (CR 608.2b). While it resolves, that is whether the target was
/// legal as the resolution began (`check_targets`) and is still there (`still_there`): an instruction that gives the target
/// hexproof, or makes it no longer what the slot asks for, doesn't keep the later ones from it. An instruction that needs more
/// of it asks for that itself (a fight, for two creatures: CR 701.14b).
///
/// Before that it is whether the target is legal now: the target is still what it was, the slot's filter still takes it, nothing
/// forbids the source to target it, and for a slot whose targets together are judged (`TargetSpec::together`), the rule still
/// allows the slot's targets together (`together_legal`), or none of them is legal (Nethroi, Apex of Death's ruling).
pub fn target_legal(cards: &'static CardTable, state: &GameState, events: &[Record], item: &StackItem, slot: usize) -> bool {
    if let Some(legal) = state.checked_legal(item, slot) {
        return legal && still_there(state, state.target(item, slot));
    }
    let targets = state.targets(item);
    legal_alone(cards, state, events, item, targets, slot).is_some_and(|spec| spec.together.is_none() || together_legal(cards, state, events, item, targets, slot, &spec))
}

/// Whether what a resolving item targeted still exists as the object, ability or player it was: one that changed zones is
/// another object (CR 400.7), a phased-out permanent is treated as though it doesn't exist (CR 702.26b), and a player who left
/// the game is gone (CR 800.4a).
fn still_there(state: &GameState, target: Target) -> bool {
    match target {
        Target::None => false,
        Target::Object(id) => live(state, id) && !state.obj(id).zone.is(ZoneKind::PhasedOut),
        Target::Ability(serial) => state.stack.iter().any(|i| i.serial == serial && i.kind != StackKind::Spell),
        Target::Player(p) => !state.player(p).lost,
    }
}

/// Checks the targets of `item` once, as its resolution begins (CR 608.2b): the item its instructions are followed with, which
/// says which of them are legal, and whether every target it chose is illegal, so that it doesn't resolve. A resolution run again from its start with the
/// answer to its question checks the same position, so it finds the same.
fn check_targets(cx: &mut Cx, mut item: StackItem) -> (StackItem, bool) {
    let count = item.target_count as usize;
    // An "up to" slot that chose nothing has nothing illegal.
    let chosen = |cx: &Cx, slot: usize| cx.s().target(&item, slot) != Target::None;
    let legal = |cx: &Cx, slot: usize| !chosen(cx, slot) || target_legal(cx.cards(), cx.s(), &cx.g.log, &item, slot);
    let Some(first_illegal) = (0..count).find(|&slot| !legal(cx, slot)) else {
        cx.st().set_target_check(&mut item, &[]);
        return (item, false);
    };
    let each: Vec<bool> = (0..count).map(|slot| slot < first_illegal || slot > first_illegal && legal(cx, slot)).collect();
    let fizzles = !(0..count).any(|slot| each[slot] && chosen(cx, slot));
    cx.st().set_target_check(&mut item, &each);
    (item, fizzles)
}

/// The spec target `slot` of `item` was chosen for, if the target is legal by itself, the item's targets being `targets`: every
/// part of `target_legal` but the rule of a slot's targets together.
fn legal_alone(cards: &'static CardTable, state: &GameState, events: &[Record], item: &StackItem, targets: &[Target], slot: usize) -> Option<TargetSpec> {
    let target = targets.get(slot).copied().unwrap_or(Target::None);
    // A slot that chose no target (an "up to" slot) has nothing to be legal (CR 601.2c).
    if target == Target::None {
        return None;
    }
    let (spec, slot_player) = slot_spec(cards, state, item, slot)?;
    // Asked as the spell or ability it is (CR 607.5): one an effect gave its source reads only its own links.
    let by = Linked { object: item.object, text: cards.linked_card(item.ability.card), acquired: item.acquired };
    // Asked as the very ability it is (`Asker::targeting`), whatever has become of its source (CR 113.7a).
    let asker = Asker::asking(
        item.object,
        item.controller,
        item_instance(item).map_or(Asking::Spell, Asking::Ability),
        Some(by).filter(|&by| by != cards.linked_to(state, item.object)),
    );
    if let Target::Object(id) = target
        && !live(state, id)
    {
        return None;
    }
    let q = Reader { cards, state, events };
    // A slot of its own sees what the slots before it chose (CR 601.2c).
    let earlier = if item.target_count > 1 { &targets[..slot] } else { &[][..] };
    // An ability's targets are judged by its own text, as it was put on the stack (CR 113.7a, `StackItem::words`).
    let text = item_text(item);
    let given = Given { q: &q, earlier, reads_earlier: Default::default(), subject: item.subject, slot_player, gift: false, x: announced_x(item), data: judged_data(state, events, item), text, chosen: item.chosen, members: item.members };
    ((spec.filter)(&given, &asker, target) && layers::can_target(cards, state, events, &asker, target)).then_some(spec)
}

/// Whether the targets of the slot target `slot` of `item` was chosen for, the item's targets being `targets`, are allowed
/// together by `spec`'s rule (`TargetSpec::together`, CR 608.2b, 115.7), its numbers read with the count its targets were chosen
/// with (`StackItem::counted`). Target `slot` is judged as one that is legal alone. Which of the others count is the slot's:
/// - "Any number of" and "up to N" targets are a set, and only its legal targets are compared (CR 608.2b: nothing is learned of
///   an illegal target; V.A.T.S.'s ruling, "the legal targets no longer all have equal toughness").
/// - A number of targets that is fixed ("two target creatures controlled by different players") says what each target is by the
///   others, so an illegal one is still read, as it is or as it last was if it has left, to judge the rest (Run Away
///   Together's, Unbury's and Secret Tunnel's rulings).
pub(crate) fn together_legal(cards: &'static CardTable, state: &GameState, events: &[Record], item: &StackItem, targets: &[Target], slot: usize, spec: &TargetSpec) -> bool {
    let counts = |i: usize| i == slot || spec.min == spec.max || legal_alone(cards, state, events, item, targets, i).is_some();
    let judged: Vec<Target> = state
        .spec_targets(item, state.spec(item, slot) as usize)
        .filter(|&i| counts(i))
        .filter_map(|i| targets.get(i).copied().filter(|&t| t != Target::None))
        .collect();
    let q = Reader { cards, state, events };
    select::targets_together(&as_item(&q, item), spec.together_at(u32::from(item.counted)).as_slice(), item.controller, item.object, &judged)
}

/// The text an item on the stack judges its targets by, where it is not its source's now: an ability's source and the words
/// it was put on the stack with (`StackItem::words`, CR 113.7a). None for a spell, which reads its own words.
pub fn item_text(item: &StackItem) -> Option<(ObjectId, Words)> {
    (item.kind != StackKind::Spell).then_some((item.object, item.words))
}

/// `q` reading `item`'s source's words as `item`'s own text has them (`item_text`): what the rule of its targets together is
/// judged with as they are changed or chosen anew (CR 115.7, 601.2c).
pub fn as_item<'a>(q: &'a dyn Query, item: &StackItem) -> Given<'a> {
    Given { q, earlier: &[], reads_earlier: Default::default(), subject: Target::None, slot_player: None, gift: false, x: None, data: [u32::MAX; 2], text: item_text(item), chosen: item.chosen, members: item.members }
}

/// What `item` carried, as its targets are judged (`Query::event_data`): a triggered ability's event's (`StackItem::data`); for
/// an activated ability, the history's head as it was activated (`activated_at`) first.
pub(crate) fn judged_data(state: &GameState, events: &[Record], item: &StackItem) -> [u32; 2] {
    if item.kind == StackKind::Activated { [activated_at(state, events, item), item.data[1]] } else { item.data }
}

/// The history's head as an activated ability on the stack was put there by its activation (CR 602.2a, `StackItem::since`). A
/// copy was not activated (CR 707.10): it is that of the activation it is a copy of, however many copies ago.
fn activated_at(state: &GameState, events: &[Record], item: &StackItem) -> u32 {
    if !item.copied {
        return item.since;
    }
    let mut serial = item.serial;
    while let Some(original) = events.iter().rev().find_map(|r| match r.event {
        Event::AbilityCopied { copy, original } if copy == serial && copy != original => Some(original),
        _ => None,
    }) {
        serial = original;
    }
    state.stack.iter().find(|i| i.kind == StackKind::Activated && i.serial == serial).or_else(|| state.left_ability(serial)).map_or(item.since, |i| i.since)
}

/// The X announced for a spell or an activated ability on the stack (CR 107.3a, 601.2b, 602.2b), its own (CR 107.3k): what
/// its targets are judged with (`Query::announced_x`). A triggered ability announces none.
pub fn announced_x(item: &StackItem) -> Option<u32> {
    (item.kind != StackKind::Triggered).then_some(item.x)
}

/// A `Query` that also says what the earlier target slots chose, for the filter of a later one.
pub struct Given<'a> {
    pub q: &'a dyn Query,
    pub earlier: &'a [Target],
    /// The subject of the event the ability triggered on.
    pub subject: Target,
    /// Whether `earlier` was read (`Query::chosen_targets`), so that the answer may turn on what the earlier slots chose.
    pub reads_earlier: std::cell::Cell<bool>,
    /// The player the slot is for (`Query::slot_opponent`), when it is one for each opponent or player, or of an opponent's choice.
    pub slot_player: Option<PlayerId>,
    /// The targets are judged as if the spell's gift were promised (`Query::gift_assumed`).
    pub gift: bool,
    /// The X announced for the spell or ability whose targets these are (`Query::announced_x`, `announced_x`).
    pub x: Option<u32>,
    /// What the event a triggered ability triggered on carried (`StackItem::data`, `Query::event_data`); `[u32::MAX; 2]` for none.
    pub data: [u32; 2],
    /// For an ability on the stack, its source and the words of its text as it was put there (`StackItem::words`): what
    /// `Query::words` of that source answers, the source's text since notwithstanding (CR 113.7a). None otherwise.
    pub text: Option<(ObjectId, Words)>,
    /// For a delayed triggered ability, the value it carries (`Delayed::chosen`, `Query::delayed_chosen`). None otherwise.
    pub chosen: Option<ChosenValue>,
    /// The objects a delayed triggered ability carries (`Delayed::members`, `Query::event_members`). Empty otherwise.
    pub members: cantrip_state::Span,
}

impl<'a> Given<'a> {
    /// `q`, reading `text`'s words of its source (`Given::text`), and saying nothing else.
    pub(crate) fn worded(q: &'a dyn Query, text: Option<(ObjectId, Words)>) -> Given<'a> {
        Given { q, earlier: &[], reads_earlier: Default::default(), subject: Target::None, slot_player: None, gift: false, x: None, data: [u32::MAX; 2], text, chosen: None, members: cantrip_state::Span::default() }
    }
}

impl Query for Given<'_> {
    fn can_attach_to(&self, attachment: ObjectId, host: ObjectId) -> bool {
        self.q.can_attach_to(attachment, host)
    }

    fn enchanting_forbidden(&self, host: ObjectId, aura: ObjectId, attaching: bool) -> bool {
        self.q.enchanting_forbidden(host, aura, attaching)
    }

    fn ability_giver(&self, asker: &Asker) -> Option<ObjectId> {
        self.q.ability_giver(asker)
    }

    fn can_untap(&self, permanent: ObjectId) -> bool {
        self.q.can_untap(permanent)
    }

    fn can_gain_life(&self, player: PlayerId) -> bool {
        self.q.can_gain_life(player)
    }

    fn goaders(&self, creature: ObjectId) -> Vec<PlayerId> {
        self.q.goaders(creature)
    }

    fn colorless_as_damage_source(&self, source: ObjectId, colors: ColorSet) -> bool {
        self.q.colorless_as_damage_source(source, colors)
    }

    fn has_granted_way(&self, card: ObjectId) -> bool {
        self.q.has_granted_way(card)
    }

    fn has_madness(&self, card: ObjectId) -> bool {
        self.q.has_madness(card)
    }

    fn has_given_flashback(&self, card: ObjectId) -> bool {
        self.q.has_given_flashback(card)
    }

    fn casting_for(&self, spell: ObjectId, kind: WayKind) -> bool {
        self.q.casting_for(spell, kind)
    }

    fn mana_could_pay(&self, mana: &[(Mana, u32, bool)], at_most: u32, cost: &ManaCost) -> bool {
        crate::mana::search::mana_could_pay(mana, at_most, cost)
    }

    fn producible_types(&self, permanent: ObjectId) -> (ColorSet, bool) {
        self.q.producible_types(permanent)
    }

    fn seen_by_all(&self, id: ObjectId) -> bool {
        self.q.seen_by_all(id)
    }

    fn speculate_resolution(&self, item: Target, settled: &dyn Fn(&cantrip_api::Speculated<'_>) -> bool, visit: &mut dyn FnMut(&cantrip_api::Speculated<'_>) -> std::ops::ControlFlow<()>) -> cantrip_api::Speculation<()> {
        self.q.speculate_resolution(item, settled, visit)
    }

    fn linked_card(&self, card: CardId) -> CardId {
        self.q.linked_card(card)
    }

    fn names_its_source(&self, waiting: Waiting) -> bool {
        self.q.names_its_source(waiting)
    }

    fn text_linked(&self, source: ObjectId) -> Linked {
        self.q.text_linked(source)
    }

    fn state(&self) -> &GameState {
        self.q.state()
    }

    fn instructing(&self) -> Option<&StackItem> {
        self.q.instructing()
    }

    fn activation_under_way(&self) -> Option<ActivationUnderWay> {
        self.q.activation_under_way()
    }

    fn is_being_declared_as_attacker(&self, id: ObjectId) -> bool {
        self.q.is_being_declared_as_attacker(id)
    }

    fn effect_controller(&self) -> Option<PlayerId> {
        self.q.effect_controller()
    }

    fn events(&self) -> &[Record] {
        self.q.events()
    }

    fn card_id(&self, def: &'static CardDef) -> CardId {
        self.q.card_id(def)
    }

    fn card(&self, id: CardId) -> &'static CardDef {
        self.q.card(id)
    }

    fn card_table(&self) -> &CardTable {
        self.q.card_table()
    }

    fn chars(&self, id: ObjectId) -> Chars {
        self.q.chars(id)
    }

    fn mana_value(&self, id: ObjectId) -> u32 {
        self.q.mana_value(id)
    }

    fn token_chars(&self, card: CardId, copy: Option<Copiable>) -> Chars {
        self.q.token_chars(card, copy)
    }

    fn copiable_colors(&self, id: ObjectId) -> ColorSet {
        self.q.copiable_colors(id)
    }

    fn lost_all_abilities(&self, id: ObjectId) -> bool {
        self.q.lost_all_abilities(id)
    }

    fn can_target(&self, asker: &Asker, target: Target) -> bool {
        self.q.can_target(asker, target)
    }

    fn things_it_could_target(&self, of: Target) -> Vec<Target> {
        self.q.things_it_could_target(of)
    }

    fn chosen_targets(&self) -> &[Target] {
        self.reads_earlier.set(true);
        self.earlier
    }

    fn event_subject(&self) -> Target {
        self.subject
    }

    fn delayed_chosen(&self) -> Option<ChosenValue> {
        self.chosen
    }

    fn event_members(&self) -> &[ObjectId] {
        self.q.state().members(self.members)
    }

    fn slot_opponent(&self) -> Option<PlayerId> {
        self.slot_player
    }

    fn gift_assumed(&self) -> bool {
        self.gift
    }

    fn announced_x(&self) -> Option<u32> {
        self.x.map(u32::from)
    }

    fn event_data(&self) -> [u32; 2] {
        self.data
    }

    fn words(&self, id: ObjectId) -> Words {
        match self.text {
            Some((source, words)) if source == id => words,
            _ => self.q.words(id),
        }
    }

    fn others_text(&self) -> OthersText<'_> {
        self.q.others_text()
    }

    /// As the game it wraps has it: a spell judged as announced has the X and kicker announced (`cast::payable::Announcing`).
    fn obj(&self, id: ObjectId) -> &Obj {
        self.q.obj(id)
    }
}

/// A read-only `Query` over a state, for checks made outside a frame's run.
pub struct Reader<'a> {
    pub cards: &'static CardTable,
    pub state: &'a GameState,
    pub events: &'a [Record],
}

impl Query for Reader<'_> {
    fn words(&self, id: ObjectId) -> Words {
        cantrip_api::words(self.cards, self.state, id)
    }

    fn others_text(&self) -> OthersText<'_> {
        OthersText::NONE
    }

    fn can_attach_to(&self, attachment: ObjectId, host: ObjectId) -> bool {
        crate::attach::host_allows(self, attachment, host, true)
    }

    fn enchanting_forbidden(&self, host: ObjectId, aura: ObjectId, attaching: bool) -> bool {
        layers::enchanting_forbidden(self.cards, self.state, self.events, host, aura, attaching)
    }

    fn ability_giver(&self, asker: &Asker) -> Option<ObjectId> {
        layers::ability_giver(self.cards, self.state, self.events, asker.by?)
    }

    fn can_untap(&self, permanent: ObjectId) -> bool {
        crate::ops::can_untap(self, self.cards, permanent)
    }

    fn can_gain_life(&self, player: PlayerId) -> bool {
        crate::ops::can_gain_life(self, self.cards, player)
    }

    fn goaders(&self, creature: ObjectId) -> Vec<PlayerId> {
        crate::static_rules::goaders(self, self.cards, creature)
    }

    fn colorless_as_damage_source(&self, source: ObjectId, colors: ColorSet) -> bool {
        crate::static_rules::colorless_as_damage_source(self, self.cards, source, colors)
    }

    fn has_granted_way(&self, card: ObjectId) -> bool {
        crate::permissions::has_granted_way(self, self.cards, card)
    }

    fn has_madness(&self, card: ObjectId) -> bool {
        !crate::static_rules::madness(self, self.cards, card).is_empty()
    }

    fn has_given_flashback(&self, card: ObjectId) -> bool {
        crate::permissions::has_given_flashback(self, self.cards, card)
    }

    fn casting_for(&self, _: ObjectId, _: WayKind) -> bool {
        // Asked with no game at hand, so of no spell being cast.
        false
    }

    fn mana_could_pay(&self, mana: &[(Mana, u32, bool)], at_most: u32, cost: &ManaCost) -> bool {
        crate::mana::search::mana_could_pay(mana, at_most, cost)
    }

    fn producible_types(&self, permanent: ObjectId) -> (ColorSet, bool) {
        crate::mana::yields::producible_types_on(self.cards, self.state, self.events, permanent)
    }

    fn linked_card(&self, card: CardId) -> CardId {
        self.cards.linked_card(card)
    }

    fn names_its_source(&self, waiting: Waiting) -> bool {
        self.cards.names_its_source(waiting)
    }

    fn text_linked(&self, source: ObjectId) -> Linked {
        self.cards.linked_to(self.state, source)
    }

    fn state(&self) -> &GameState {
        self.state
    }

    fn events(&self) -> &[Record] {
        self.events
    }

    fn card_id(&self, def: &'static CardDef) -> CardId {
        self.cards.id_of(def)
    }

    fn card(&self, id: CardId) -> &'static CardDef {
        self.cards.get(id)
    }

    fn card_table(&self) -> &CardTable {
        self.cards
    }

    /// As the game's own queries read it (`Game`, `Cx`): a phased-out permanent as it last existed phased in, which is
    /// what a target's filter re-checked on resolution reads of a source that has phased out (CR 608.2b, 608.2h, 113.7a,
    /// 702.26b) - not the live projection, which other permanents' static abilities still change.
    fn chars(&self, id: ObjectId) -> Chars {
        layers::source_chars(self.cards, self.state, self.events, id)
    }

    fn token_chars(&self, card: CardId, copy: Option<Copiable>) -> Chars {
        layers::token_chars(self.cards, card, copy)
    }

    fn copiable_colors(&self, id: ObjectId) -> ColorSet {
        layers::copiable_colors(self.cards, self.state(), id)
    }

    fn lost_all_abilities(&self, id: ObjectId) -> bool {
        layers::lost_all_abilities(self.cards, self.state, self.events, id)
    }

    fn can_target(&self, asker: &Asker, target: Target) -> bool {
        layers::can_target(self.cards, self.state, self.events, asker, target)
    }

    fn things_it_could_target(&self, of: Target) -> Vec<Target> {
        crate::ops::things_it_could_target(self, of)
    }
}

/// Where a spell goes as it leaves the stack other than to the battlefield: its owner's graveyard (CR 608.2n, 701.6a,
/// 608.2b), unless a replacement effect sends it elsewhere. Among them are the spell's own (`its_own_exile`) and, as it
/// resolves, the rules' "instead of putting it into its owner's graveyard as it resolves" for how it was cast: an Adventure's
/// exile (CR 716.3d), an Omen's shuffle into its owner's library (CR 721.3d) and rebound's exile (CR 702.88a). Each is a
/// replacement effect (CR 614.1a), ordered by the spell's controller with the others that would change the move (CR 616.1,
/// `replace`); what follows one - the card on an Adventure, rebound's delayed trigger - follows only if it applied.
///
/// `items` leave together, as one instruction makes them (CR 608.2c: "counter all spells", `counter_items`): their moves are one
/// batch, so an ability that triggers on "one or more" of them triggers once (CR 603.2c), and the copies among them cease to
/// exist at once. Abilities among them are already gone.
fn leave_stack(cx: &mut Cx, items: &[StackItem], reason: ZoneReason) {
    let resolving = reason == ZoneReason::Resolve;
    let mut ceasing = Vec::new();
    let mut moves = Vec::new();
    for item in items.iter().filter(|i| i.kind == StackKind::Spell) {
        let obj = cx.s().obj(item.object).clone();
        // A copy of a card leaves the stack for nowhere: it ceases to exist (CR 707.10a, 723.3c). A copy of an Omen is an Omen
        // too (CR 721.3c): resolving, its owner's library is still shuffled, though the copy, in no zone it can be in, is not
        // put there (CR 707.10a, 704.5e).
        if obj.card_copy {
            ceasing.push(item.object);
            if item.way == WAY_OMEN && resolving {
                crate::turn::shuffle_library(cx, obj.owner);
            }
            continue;
        }
        let def = cx.card(obj.card);
        // Paradigm (CR 702.192a): "exile this spell" as it resolves, an instruction of the spell; a spell that is countered or
        // fizzles is not exiled.
        if def.paradigm.is_some() && resolving {
            ops::move_to_for(cx, item.object, Zone::exile(obj.owner), reason);
            continue;
        }
        let moving = ops::Moving {
            adventure: resolving && item.way == WAY_ADVENTURE,
            omen: resolving && item.way == WAY_OMEN,
            // "If this spell was cast from your hand" (CR 702.88a, 109.5): "your" is this spell's controller.
            // Hands belong to their cards' owners (CR 400.3), including a card another player casts from that hand.
            rebound: resolving && cx.chars(item.object).keywords.has(Keyword::Rebound) && obj.cast_from == Some(ZoneKind::Hand) && obj.owner == item.controller,
            ..ops::Moving::to(item.object, Zone::graveyard(obj.owner))
        };
        moves.push(its_own_exile(cx, item, moving, reason));
    }
    if !ceasing.is_empty() {
        ops::copies_leave_the_stack(cx, &ceasing);
    }
    if !moves.is_empty() {
        ops::move_together(cx, &moves, reason);
    }
}

/// `moving`, the spell `item`'s move off the stack, with the spell's own replacement effects of that move (CR 614.1a), which
/// the core orders with the others that would change it by the spell's controller (CR 616.1, `replace`): flashback's
/// "exile this card instead of putting it anywhere else any time it would leave the stack" (CR 702.34a) - printed, given by a
/// permission or a permanent - harmonize's (CR 702.180a) and aftermath's (CR 702.127a), of a move anywhere but exile; and
/// "if that spell would be put into your graveyard, exile it instead", which the effect that had it cast made
/// (`StackItem::exile_instead`), of a move to the graveyard alone.
pub(crate) fn its_own_exile(cx: &Cx, item: &StackItem, moving: ops::Moving, reason: ZoneReason) -> ops::Moving {
    let card = cx.s().obj(item.object).card;
    let flashback = item.flashback || (item.way > 0 && cx.card(card).ways.get(item.way as usize - 1).is_some_and(|w| w.exile_after));
    // "Instead of putting it into your graveyard as it resolves" (Goliath Daydreamer, Lilah) is of the resolution alone: a spell
    // that is countered does not resolve and goes to the graveyard (CR 701.6a).
    let exile_instead = if reason == ZoneReason::Resolve { item.exile_instead } else { item.exile_instead.without(ExileInstead::Dream).without(ExileInstead::Plot) };
    ops::Moving { flashback, exile_instead, ..moving }
}

pub fn resolve(cx: &mut Cx) -> R<Flow> {
    let flow = resolve_inner(cx, false);
    // Only a run that made such a control has one to end (`Takeback::controls_until_resolved`), or one that goes on from an
    // earlier stage, which may have made it (`Game::ask_then`).
    if matches!(flow, Ok(Flow::Done)) && (cx.g.takeback.controls_until_resolved || cx.s().agenda.get(cx.frame).is_some_and(|f| f.staged)) {
        end_resolving_control(cx);
    }
    flow
}

/// The resolving item has finished resolving in a run that made a control of a player until then: it ends
/// (`end_resolution_control`), off the ordinary path.
#[cold]
#[inline(never)]
fn end_resolving_control(cx: &mut Cx) {
    if let Some(serial) = cx.resolving().map(|i| i.serial) {
        end_resolution_control(cx, serial);
    }
}

/// The normal resolver, allowed to summarize only a declared terminal mana instruction for
/// CR 106.7. Opaque effects and all preparation instructions still execute normally.
pub(crate) fn resolve_for_mana_capability(cx: &mut Cx) -> R<Flow> {
    resolve_inner(cx, true)
}

/// Who controls each seat now (CR 724), in seat order: what `ops::record_player_control` compares with afterwards.
pub(crate) fn player_controllers(s: &GameState) -> Vec<PlayerId> {
    s.seats().map(|p| s.controlled_by(p)).collect()
}

/// The spell `item` begins to resolve (CR 608.2): every effect waiting to control a player while it resolves
/// (`ControlWindow::Resolution`, CR 724.2) becomes the control of that player until it finishes (`Duration::UntilResolved`),
/// with the timestamp it was created with (CR 724.1a). One whose controller has left the game gives none (CR 800.4a).
#[inline]
fn begin_resolution_control(cx: &mut Cx, item: &StackItem) {
    if cx.s().effects.iter().any(|e| waits_on_resolution(e, item)) {
        begin_resolution_control_now(cx, item);
    }
}

/// Whether `e` waits to control a player while `item` resolves (`ControlWindow::Resolution`).
#[inline]
fn waits_on_resolution(e: &ContinuousEffect, item: &StackItem) -> bool {
    matches!(e.kind, EffectKind::ControlNext { window: ControlWindow::Resolution, .. }) && e.affected == item.object
}

/// `begin_resolution_control` where some effect waits on `item`, off the ordinary path.
#[cold]
#[inline(never)]
fn begin_resolution_control_now(cx: &mut Cx, item: &StackItem) {
    let waiting = |e: &ContinuousEffect| waits_on_resolution(e, item);
    let controllers = player_controllers(cx.s());
    let pending: Vec<ContinuousEffect> = cx.s().effects.iter().copied().filter(waiting).collect();
    cx.st().effects_retain(|e| !waiting(e));
    for e in pending {
        if let EffectKind::ControlNext { player, .. } = e.kind
            && cx.s().in_game(e.controller)
        {
            cx.st().effect_push(ContinuousEffect { kind: EffectKind::ControlsPlayer(player), duration: Duration::UntilResolved(item.serial), ..e });
            cx.g.takeback.controls_until_resolved = true;
        }
    }
    // An effect that begins changes the game with no event (CR 603.8). It is no instruction of the spell, which has carried
    // out none yet (CR 608.2c), so it is judged before the first (`StateCheck`).
    cx.state_changed();
    ops::record_player_control(cx, &controllers);
    cx.judge_if_due();
}

/// The stack item with `serial` has finished resolving (CR 608.2n, 608.3): the control of a player that lasted until then
/// ends (`Duration::UntilResolved`, CR 724.2).
fn end_resolution_control(cx: &mut Cx, serial: u32) {
    let ends = |e: &ContinuousEffect| e.duration == Duration::UntilResolved(serial);
    if !cx.s().effects.iter().any(ends) {
        return;
    }
    // The last instruction of what resolved is done, and what it changed is judged apart from the control's end (`StateCheck`).
    cx.judge_if_due();
    let controllers = player_controllers(cx.s());
    cx.st().effects_retain(|e| !ends(e));
    cx.state_changed();
    ops::record_player_control(cx, &controllers);
}

/// Executes the generated effect itself, in play and in hypothetical resolution. Summarization
/// is requested only for the outer ability in a capability query, never for nested callbacks.
pub(crate) fn triggered_effect(cx: &mut Cx, item: &StackItem, def: &TriggeredDef, summarize: bool) -> Result<(), Suspend> {
    let Some(combination) = def.mana_combination else { return (def.effect)(cx, item); };
    let count = (combination.prepare)(cx, item)?;
    // Only a capability advice copy summarizes: for any positive fixed total, every listed color can occur and no
    // other color can. Record types, never invented representative amounts or partial game-state output.
    if summarize && let Some(chance) = cx.g.hypothetical_chance.as_mut() {
        if count > 0 { chance.terminal_types |= combination.colors.0; }
        Ok(())
    } else {
        Game::add_mana_in_any_combination(cx,
            &cx.item_asker(item, item.controller), combination.colors, count)
    }
}

fn resolve_inner(cx: &mut Cx, summarize_terminal_mana: bool) -> R<Flow> {
    // The item this frame resolves (`Cx::resolving`), wherever it is: what it cast or copied as it resolved went above it.
    let Some(&item) = cx.resolving() else { return Ok(Flow::Done) };
    // Nothing of the ability's own text is read yet (`Cx::own_text`), whatever a run cut short by a panic left.
    cx.g.own_text.set(false);
    // CR 608.2b: a spell or ability whose every target has become illegal does nothing. A staged run goes on with the check
    // its first stage made, as it has begun to resolve.
    let (item, fizzles) = match cx.s().agenda.get(cx.frame).map_or(TargetCheck::NOT_MADE, |f| f.target_check) {
        TargetCheck::NOT_MADE => check_targets(cx, item),
        target_check => (StackItem { target_check, ..item }, false),
    };
    let flow = resolve_checked(cx, item, fizzles, summarize_terminal_mana);
    let at = cx.frame;
    if matches!(flow, Err(Stop::Suspend)) && cx.s().agenda.get(at).is_some_and(|f| f.staged && f.target_check != item.target_check) {
        cx.st().update_frame(at, |f| f.target_check = item.target_check);
    }
    flow
}

/// Resolves `item`, its targets checked (`check_targets`): `fizzles` when all of them are illegal.
fn resolve_checked(cx: &mut Cx, item: StackItem, mut fizzles: bool, summarize_terminal_mana: bool) -> R<Flow> {
    let on_stack = |cx: &Cx| cx.s().stack.iter().rposition(|i| i.serial == item.serial);

    // CR 702.103e: a bestowed Aura spell whose target is illegal does not fizzle: it ceases to be bestowed and resolves as
    // the creature spell it is.
    if fizzles && item.kind == StackKind::Spell && cx.s().obj(item.object).bestowed {
        cx.st().update_obj(item.object, |o| o.bestowed = false);
        fizzles = false;
    }
    // CR 702.140b, 608.3b: a mutating creature spell whose target is illegal ceases to be one, and resolves as the creature
    // spell it is, put onto the battlefield under its controller's control.
    let mutating = item.kind == StackKind::Spell && crate::merge::mutating(cx, item.object);
    if fizzles && mutating {
        crate::merge::cease_mutating(cx, item.object);
        fizzles = false;
    }
    // CR 101.1: "this ability still resolves if its target becomes illegal" (Gilded Drake).
    if fizzles && item.kind == StackKind::Triggered && matches!(cx.cards().ability(item.ability), AbilityDef::Triggered(t) if t.resolves_without_legal_targets) {
        fizzles = false;
    }

    match item.kind {
        StackKind::Spell => {
            let def = cx.card(face(cx.cards(), cx.s(), item.object));
            if fizzles {
                if let Some(at) = on_stack(cx) {
                    cx.st().stack_remove(at);
                }
                leave_stack(cx, std::slice::from_ref(&item), ZoneReason::Counter);
                return Ok(Flow::Done);
            }
            // It resolves (CR 608.2): who controls a player while it does (CR 724.2) is settled first.
            begin_resolution_control(cx, &item);
            // Gift (CR 702.174b, 702.174j): the chosen opponent gets it before any of the spell's other effects, and
            // only as the spell resolves. A spell that was countered or fizzled gave nothing. Whoever left the game
            // gets nothing (CR 800.4a). A permanent spell gives it when it enters (`cantrip_mechanics::gift`).
            if let (Some(gift), Some(to)) = (def.gift, item.gift)
                && (cx.chars(item.object).is(CardType::Instant) || cx.chars(item.object).is(CardType::Sorcery))
            {
                if !cx.s().player(to).lost {
                    (gift.give)(cx, to)?;
                }
                cx.emit(Event::GaveGift { player: item.controller, to, gift: gift.kind });
            }
            let fused = if item.way == WAY_FUSED && def.fuse { def.split } else { None };
            if def.spell.is_some() || fused.is_some() {
                // With text spliced onto it, its own instructions are followed with its own targets.
                let own = if item.data[0] > 0 {
                    let specs = own_specs(cx.cards(), cx.s(), &item).len();
                    without_spliced(&part(cx, &item, 0..specs))
                } else {
                    item
                };
                match (def.modal, def.spell, fused) {
                    (_, _, Some((left, right))) => run_fused(cx, &own, left, right)?,
                    (Some(modal), _, None) => run_modes(cx, &own, modal)?,
                    (None, Some(spell), None) => (spell.effect)(cx, &own)?,
                    (None, None, None) => {}
                };
                // Paradigm's spell ability that makes its delayed trigger follows the card's own text (CR 702.192a); "exile
                // this spell" is `leave_stack`'s.
                if let Some(paradigm) = def.paradigm {
                    paradigm(cx, &own)?;
                }
                // The text spliced onto it follows its own (CR 702.47b).
                run_spliced(cx, &item)?;
                // CR 608.2m: a spell that put itself somewhere as an instruction (Time Spiral exiles itself, Green Sun's
                // Zenith shuffles itself into its library) has left the stack already, and goes nowhere more.
                if let Some(at) = cx.s().stack.iter().position(|i| i.kind == StackKind::Spell && i.object == item.object) {
                    cx.st().stack_remove(at);
                    leave_stack(cx, std::slice::from_ref(&item), ZoneReason::Resolve);
                }
            } else if mutating && let Some(target) = item.target(0).object().filter(|_| crate::merge::mutating(cx, item.object)) {
                // CR 702.140c, 608.3d: with its target legal, it merges with it rather than entering.
                crate::merge::merge(cx, &item, target)?;
            } else if cx.s().obj(item.object).card_copy {
                // A copy of a permanent spell becomes a token as it resolves (CR 707.10f).
                if let Some(at) = on_stack(cx) {
                    ops::resolve_copy_as_token(cx, &item, at)?;
                    if cx.s().obj(item.object).became.is_some_and(|token| cx.s().obj(token).zone.is(ZoneKind::Battlefield)) {
                        end_step_riders(cx, &item, None);
                    }
                }
            } else {
                let kept = kept_end_step_rider(cx, &item);
                // A permanent spell whose sneak cost was paid enters tapped and attacking what the creature returned to
                // pay it was attacking (CR 702.190b), which the cast kept in `subject`.
                let attacking = item.attacking;
                // A face-down spell (CR 708.4) enters with the same characteristics it had as a spell (CR 702.37c,
                // 702.168b): it is a face-down permanent as it arrives, so what replaces its entering judges that, and its
                // card's own "enters" replacements do not apply (CR 708.3), as for a card put onto the battlefield face down.
                if let Some(values) = cx.s().obj(item.object).face_down_values() {
                    cx.st().update_obj(item.object, |o| o.copy = Some(Copiable::of(values)));
                }
                cx.one_event(|cx| -> R<()> {
                    // It leaves with its owner, who may have left the game at one of these questions (CR 800.4a).
                    if !live(cx.s(), item.object) {
                        return Ok(());
                    }
                    // A permanent spell becomes a permanent (CR 608.3), its entering replacements applied first, while it
                    // is still on the stack (CR 614.12).
                    let mut entering = Entering {
                        tapped: attacking,
                        // A prototyped spell becomes a permanent with the same prototyped characteristics (CR 719.3b), which are its
                        // copiable values (CR 719.2a) until it leaves the battlefield (CR 719.4).
                        copy: if item.way == WAY_PROTOTYPE { cx.s().obj(item.object).copy } else { None },
                        // An Aura spell enters attached to what it targeted (CR 303.4f, 608.3b).
                        attach: if def.enchant.is_some() { item.target(0).object() } else { None },
                        attach_player: if def.enchant.is_some() { item.target(0).player() } else { None },
                        x: item.x,
                        // It enters with the face up that was face up on the stack (CR 712.10): cast as its back face, or
                        // transformed, that one (CR 712.8a-b).
                        transformed: cx.s().obj(item.object).transformed,
                        ..Entering::new(item.object, item.controller)
                    };
                    // One that was no Aura spell but enters as an Aura (Copy Enchantment as a copy of Pacifism) targeted nothing, so
                    // its controller chooses what it enchants as it enters (CR 303.4f).
                    let host = cx.working_out(|cx| {
                        ops::prepare_entry(cx, &mut entering)?;
                        if def.enchant.is_some() { Ok(true) } else { crate::attach::resolving_as_aura(cx, &mut entering) }
                    })?;
                    // CR 303.4i, 608.3c: an Aura spell whose target is still legal, but which as it would exist on the
                    // battlefield (CR 614.12) can't legally enchant it, doesn't enter, and is put into its owner's graveyard
                    // instead - what its target check doesn't ask: "can't be enchanted by other Auras" (CR 303.4), an Aura that
                    // would be a creature (CR 303.4d). Protection from the Aura made its target illegal, so it didn't resolve
                    // (CR 702.16b, 608.3b).
                    let entry = ops::attached_entry(cx, &entering, &[item.object]);
                    let cant_enchant = entry == ops::AttachedEntry::Stays;
                    // One that would be no Aura there - a daybound Aura spell whose permanent enters with its night face up
                    // (CR 702.145b) - enters attached to nothing (Curse of Leeches' ruling).
                    if entry == ops::AttachedEntry::Unattached {
                        (entering.attach, entering.attach_player) = (None, None);
                    }
                    if let Some(at) = on_stack(cx) {
                        cx.st().stack_remove(at);
                    }
                    // CR 701.27j: one that would enter with an instant or sorcery face up - turned over as it enters, by its
                    // daybound at night (CR 702.145b) - doesn't enter, and is put into its owner's graveyard instead (CR 304.4,
                    // 307.4).
                    // With nothing it could enchant, that Aura goes there too (CR 303.4g).
                    if cant_enchant || !host || ops::instant_or_sorcery_entering(cx, item.object, entering.transformed) {
                        leave_stack(cx, std::slice::from_ref(&item), ZoneReason::Resolve);
                        return Ok(());
                    }
                    ops::move_together(
                        cx,
                        &[ops::Moving {
                            entering: Some(entering),
                            attacking: attacking.then_some(item.subject),
                            ..ops::Moving::to(item.object, Zone::BATTLEFIELD)
                        }],
                        ZoneReason::Resolve,
                    );
                    Ok(())
                })?;
                // CR 608.3e: one a static ability keeps from entering, as it would exist there with what the replacement
                // effects made of its entry (CR 614.17c-d), was not put onto the battlefield: its controller puts it into its
                // owner's graveyard - the example of CR 608.3e, a Clone entering as a copy of Dryad Arbor under Worms of the
                // Earth.
                if live(cx.s(), item.object) && cx.s().obj(item.object).zone.is(ZoneKind::Stack) {
                    leave_stack(cx, std::slice::from_ref(&item), ZoneReason::Resolve);
                }
                if let Some(new) = cx.s().obj(item.object).became
                    && cx.s().obj(new).zone.is(ZoneKind::Battlefield)
                {
                    end_step_riders(cx, &item, kept);
                    // "If you cast it any time a sorcery couldn't have been cast, the controller of the permanent it becomes
                    // sacrifices it at the beginning of the next cleanup step": a static ability that functions on the stack
                    // creates the rules' delayed triggered ability as the permanent is put onto the battlefield (CR 608.3g,
                    // 603.7a), about that permanent, controlled by the spell's controller (CR 603.7d) - if the spell was cast
                    // at such a time by its own permission (`cast`).
                    if def.untimely_cleanup_rider
                        && cx.s().obj(item.object).marks.untimely_by_own_flash
                    {
                        let since = cx.g.log.len() as u32;
                        let ability = AbilityRef { card: cx.cards().intrinsic, index: cantrip_api::intrinsic::UNTIMELY_SACRIFICE };
                        cx.st().delayed_push(cantrip_state::Delayed { chosen: None,
                            when: DelayedWhen::Step { step: Step::Cleanup, on_turn_of: None },
                            source: item.object,
                            controller: item.controller,
                            ability,
                            subject: Target::Object(new),
                            members: cantrip_state::Span::default(),
                            since,
                            acquired: Acquired::OWN,
                            words: None,
                            unless: None,
                        });
                    }
                }
            }
            // It has resolved (CR 608.2, 608.3), for the history: paradigm's "the first time a spell you control with this
            // spell's name has resolved this game" (CR 702.192a).
            let card = cx.s().obj(item.object).card;
            let resolved = record_resolved(cx, &item, AbilityRef::spell(card));
            resolution_triggers(cx, resolved);
        }
        StackKind::Activated | StackKind::Triggered => {
            // The ability's condition and instructions are its own text, as it was put on the stack (CR 113.7a,
            // `StackItem::words`), whatever has changed its source's since.
            // An intervening "if" no longer true: the ability does nothing (CR 603.4).
            let holds = item.kind != StackKind::Triggered || cx.own_text(true, |cx| crate::settle::still_holds(cx, &item));
            let mut resolved = None;
            // Where its last instruction ends in the history: the mana it added is recorded there (`noting_mana_added`).
            let mut done_at = 0;
            if !fizzles && holds {
                let instructions = |cx: &mut Cx| cx.own_text(true, |cx| match cx.cards().ability(item.ability) {
                    AbilityDef::Activated(ActivatedDef { modal: Some(modal), .. }) => run_modes(cx, &item, modal),
                    AbilityDef::Activated(a) => (a.effect)(cx, &item),
                    AbilityDef::Triggered(TriggeredDef { modal: Some(modal), .. }) => run_modes(cx, &item, modal),
                    AbilityDef::Triggered(t) => triggered_effect(cx, &item, t, summarize_terminal_mana),
                    AbilityDef::Static(_) | AbilityDef::PlayRule(_) | AbilityDef::RegenerationBan(_) | AbilityDef::GameEnd(_) | AbilityDef::CostChange(_) | AbilityDef::BlockAllowance(_) | AbilityDef::BandsWithOthers(_) | AbilityDef::Absorb(_) | AbilityDef::ExileOnLeave(_) | AbilityDef::EntersWith(_) | AbilityDef::TriggersAgain(_) | AbilityDef::GrantedWay(_) | AbilityDef::Replacement(_) | AbilityDef::Prevention(_) | AbilityDef::PayWith(_) => unreachable!("a static ability is never on the stack"),
                });
                crate::pay::window::noting_mana_added(cx, item.object, |cx| {
                    let done = instructions(cx);
                    done_at = cx.g.log.len() as u32;
                    done
                })?;
                // It has resolved (CR 608.2m: "the first time this ability has resolved this turn").
                resolved = Some(record_resolved(cx, &item, item.ability));
            }
            // It leaves the stack as it finishes resolving (CR 608.2n), found by its serial: what it did may have taken an
            // item below it off the stack (Ertai Resurrected countering an ability), moving it down. An ability that ended
            // the turn has left the stack already, with everything else on it (CR 725.1b).
            if let Some(now) = on_stack(cx) {
                cx.st().stack_remove(now);
            }
            if let Some(resolved) = resolved {
                crate::pay::window::mana_added_triggers(cx, item.object, done_at)?;
                resolution_triggers(cx, resolved);
            }
        }
    }
    Ok(Flow::Done)
}

/// Records that `item` has resolved (CR 608.2n, 608.3), as the last thing it did, with it as the record's cause; where in the
/// history, for `resolution_triggers`.
fn record_resolved(cx: &mut Cx, item: &StackItem, ability: AbilityRef) -> usize {
    let at = cx.g.log.len();
    cx.record_by(Event::Resolved { source: item.object, ability, serial: item.serial }, item.instance);
    at
}

/// What the resolution recorded at `resolved` triggers (CR 603.2), looked for once the spell or ability has left the stack,
/// which is the end of its resolution (CR 608.2n): "an ability that triggers when another ability resolves ... triggers when all
/// of its instructions ... have been followed and it has been removed from the stack" (Tom Bombadil's ruling). So a permanent the
/// resolution itself put onto the battlefield is there to see it, and no state-based action has been checked since (CR 704.3).
/// Nothing is looked for while no ability in the game could trigger on it (`settle::listened`).
fn resolution_triggers(cx: &mut Cx, resolved: usize) {
    if crate::settle::listened(cx, &cx.cards().resolved) {
        ops::settle_at_once(cx);
        crate::library_visibility::sync(cx);
        let event = cx.g.log[resolved].event;
        crate::settle::collect_triggers(cx, &event, None, resolved);
    }
}

/// Counters a spell (CR 701.6) with "if that spell is countered this way, put it [`to`] instead of into that player's graveyard"
/// (Remand's hand, Memory Lapse's library top, Force of Negation's exile). The countered spell is put into its owner's
/// graveyard (CR 701.6a), and the counterspell's "instead" is a replacement of that move (CR 614.1a,
/// `ZoneChange::countered_to`) that applies before every other (a self-replacement effect, CR 614.15, 616.1a); the others, such as
/// flashback's exile, are judged of where it sends the spell. A spell that can't be countered stays.
pub fn counter_to(cx: &mut Cx, spell: ObjectId, to: CounterTo) {
    if let Some(moving) = countered(cx, spell, CounteredTo::Zone(to)) {
        ops::move_together(cx, &[moving], ZoneReason::Counter);
    }
}

/// `spell` is countered (CR 701.6a) and off the stack's list: its card's move to its owner's graveyard, which the counterspell sends
/// `to` instead. None if nothing is left to move: it can't be countered and stays, or it is a copy and ceases to exist (CR 707.10a).
fn countered(cx: &mut Cx, spell: ObjectId, to: CounteredTo) -> Option<ops::Moving> {
    let at = cx.s().stack.iter().position(|i| i.kind == StackKind::Spell && i.object == spell)?;
    if !can_be_countered(cx, spell) {
        return None;
    }
    cx.emit(Event::Countered { spell });
    let item = cx.st().stack_remove(at);
    let obj = cx.s().obj(item.object).clone();
    if obj.card_copy {
        ops::copies_leave_the_stack(cx, &[item.object]);
        return None;
    }
    let moving = ops::Moving { countered_to: Some(to), ..ops::Moving::to(item.object, Zone::graveyard(obj.owner)) };
    Some(its_own_exile(cx, &item, moving, ZoneReason::Counter))
}

/// Counters a spell (CR 701.6) with "if [it] is countered this way, put that card onto the battlefield under your control
/// instead of into its owner's graveyard" (Desertion): a self-replacement effect of its move to the graveyard, as `counter_to`'s
/// is (CR 614.15, 616.1a). A spell that can't be countered stays, and a copy of a spell ceases to exist (CR 707.10a).
pub fn counter_onto_battlefield(cx: &mut Cx, spell: ObjectId, player: PlayerId) -> R<()> {
    match countered(cx, spell, CounteredTo::Battlefield(player)) {
        Some(moving) => ops::countered_onto_battlefield(cx, moving, player),
        None => Ok(()),
    }
}

/// A spell leaves the stack without being countered (CR 400.3): "return target spell to its owner's hand" (Sink
/// into Stupor), "its owner puts it on their choice of the top or bottom of their library" (Subtlety). Nothing says
/// "counter", so it works on a spell that can't be countered and no one sees it countered.
pub fn remove_spell(cx: &mut Cx, spell: ObjectId, to: CounterTo) {
    if let Some(at) = cx.s().stack.iter().position(|i| i.kind == StackKind::Spell && i.object == spell) {
        send_spell(cx, at, to, ZoneReason::Other);
    }
}

/// Takes the spell at `at` off the stack and into the zone `to` names, its owner's.
fn send_spell(cx: &mut Cx, at: usize, to: CounterTo, reason: ZoneReason) {
    let item = cx.st().stack_remove(at);
    let obj = cx.s().obj(item.object).clone();
    if obj.card_copy {
        ops::copies_leave_the_stack(cx, &[item.object]);
        return;
    }
    let zone = match to {
        CounterTo::Hand => Zone::hand(obj.owner),
        CounterTo::LibraryTop | CounterTo::LibraryBottom => Zone::library(obj.owner),
        CounterTo::Exile => Zone::exile(obj.owner),
    };
    // Flashback's "instead of putting it anywhere else" (CR 702.34a) replaces a move to a hand or a library too, as the
    // replacement effects of the spell's own do (`its_own_exile`); a cast's "if that spell would be put into your
    // graveyard" does not.
    let new = ops::move_together(cx, &[its_own_exile(cx, &item, ops::Moving::to(item.object, zone), reason)], reason).first().copied().unwrap_or(item.object);
    if to == CounterTo::LibraryBottom && cx.s().obj(new).zone.is(ZoneKind::Library) {
        cx.st().zone_remove(zone, new);
        cx.st().zone_push(zone, new);
    }
}

pub fn counter(cx: &mut Cx, spell: ObjectId) {
    if let Some(at) = cx.s().stack.iter().position(|i| i.kind == StackKind::Spell && i.object == spell) {
        counter_at(cx, &[at]);
    }
}

/// Counters a spell or an ability on the stack (CR 701.6): `hint` is where the item was when it was announced, tried
/// first so that two items of one source are told apart; a countered ability just ceases to exist.
pub fn counter_item(cx: &mut Cx, object: ObjectId, hint: usize) {
    counter_items(cx, &[(object, hint)]);
}

/// Counters spells and abilities on the stack with one instruction (CR 701.6, 608.2c), each found as `counter_item` finds it:
/// "counter all spells your opponents control and all abilities your opponents control" (Glen Elendra's Answer), Counterflux's
/// overloaded "counter each spell you don't control". Returns how many were countered.
pub fn counter_items(cx: &mut Cx, items: &[(ObjectId, usize)]) -> u32 {
    let stack = &cx.s().stack;
    let mut at: Vec<usize> = Vec::with_capacity(items.len());
    for &(object, hint) in items {
        let found = if stack.get(hint).is_some_and(|i| i.object == object) { Some(hint) } else { stack.iter().rposition(|i| i.object == object) };
        if let Some(found) = found.filter(|f| !at.contains(f)) {
            at.push(found);
        }
    }
    counter_at(cx, &at)
}

/// Whether a spell can be countered (CR 101.2, 701.6a): not one that "can't be countered", printed or given (Frenzied Baloth),
/// nor one whose own text says so under a condition that is true now (`static_rules::spell_says_it_cant_be_countered`: Demonfire),
/// nor one a permanent's static ability says so of (`static_rules::spell_cant_be_countered`: Spellbreaker Behemoth),
/// nor the one a "the next spell you cast this turn can't be countered" effect marked as it was cast (Mistrise Village), nor
/// one a resolved rule about spells takes in now (`LastingRuleKind::CantBeCountered`, CR 611.2c: Veil of Summer's "spells you
/// control can't be countered this turn") - or, by what is countering it, `spell_cant_counter`.
fn can_be_countered(cx: &Cx, spell: ObjectId) -> bool {
    !cx.chars(spell).keywords.has(Keyword::CantBeCountered)
        && !cx.s().obj(spell).marks.cant_be_countered
        && !crate::static_rules::spell_says_it_cant_be_countered(cx, spell)
        && !crate::static_rules::spell_cant_be_countered(cx, spell)
        && crate::static_rules::lasting_rules_on(cx, cx.cards(), spell, LastingRuleKind::CantBeCountered).next().is_none()
        && !spell_cant_counter(cx, spell)
}

/// Whether what would counter `spell` now is a spell of a color that can't (`LastingRuleKind::CantBeCounteredBySpellsOf`: Autumn's
/// Veil's "can't be countered by blue or black spells", CR 101.2, 701.6a): the spell whose own instructions are being carried
/// out (`Cx::instructing`), of the colors it has now, or had as it last was if it has left the stack as it resolves (CR
/// 608.2h). An ability is no spell, nor is a mana ability or a replacement effect that does something in the middle of a
/// spell's resolution. The colors are worked out only where a rule names some.
fn spell_cant_counter(cx: &Cx, spell: ObjectId) -> bool {
    let Some(by) = cx.instructing().filter(|item| item.kind == StackKind::Spell).map(|item| item.object) else { return false };
    let named = |rule| match rule {
        LastingRuleKind::CantBeCounteredBySpellsOf(colors) => Some(colors),
        _ => None,
    };
    let of = |colors| crate::layers::source_chars(cx.cards(), cx.s(), &cx.g.log, by).colors.intersects(colors);
    crate::static_rules::lasting_rule_of_colors(cx, spell, named, of)
}

/// Whether countering what `countered` names would counter it now (`Game::can_be_countered`): a spell on the stack that
/// `can_be_countered`, an ability on the stack (by its serial) no static ability keeps from being countered - the judgments
/// `counter_to` and `counter_at` make - and nothing that has left the stack.
pub fn would_counter(cx: &Cx, countered: Target) -> bool {
    match countered {
        Target::Object(spell) => cx.s().stack.iter().any(|i| i.kind == StackKind::Spell && i.object == spell) && can_be_countered(cx, spell),
        Target::Ability(serial) => cx
            .s()
            .stack
            .iter()
            .find(|i| i.kind != StackKind::Spell && i.serial == serial)
            .is_some_and(|item| !crate::static_rules::ability_cant_be_countered(cx, item)),
        _ => false,
    }
}

/// Counters the items at `at` on the stack together (CR 701.6, 608.2c): what can't be countered stays (CR 101.2, 701.6a; a
/// spell's own characteristics or a static ability's say so of an ability, `static_rules::ability_cant_be_countered`); a
/// countered ability ceases to exist; the countered spells are announced as one batch and leave the stack for their owners'
/// graveyards in one move (`leave_stack`), so an ability that triggers on "one or more" of either triggers once (CR 603.2c).
/// Returns how many were countered.
fn counter_at(cx: &mut Cx, at: &[usize]) -> u32 {
    let mut at: Vec<usize> = at
        .iter()
        .copied()
        .filter(|&a| {
            let item = cx.s().stack[a];
            match item.kind {
                StackKind::Spell => can_be_countered(cx, item.object),
                StackKind::Activated | StackKind::Triggered => !crate::static_rules::ability_cant_be_countered(cx, &item),
            }
        })
        .collect();
    // Announced before they leave the stack: what triggers on a spell being countered looks back on the game as it was just
    // before (CR 603.10e), the spells still on the stack.
    let countered: Vec<Event> =
        at.iter().map(|&a| cx.s().stack[a]).filter(|i| i.kind == StackKind::Spell).map(|i| Event::Countered { spell: i.object }).collect();
    match countered.len() {
        0 => {}
        1 => cx.emit(countered[0]),
        _ => cx.emit_batch(&countered, None),
    }
    // Taken off from the top down, so the places below stay where they were found.
    at.sort_unstable_by(|a, b| b.cmp(a));
    let leaving: Vec<StackItem> = at.iter().map(|&a| cx.st().stack_remove(a)).collect();
    leave_stack(cx, &leaving, ZoneReason::Counter);
    leaving.len() as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn never(_: &dyn Query, _: ObjectId, _: &Event) -> Option<Fired> {
        None
    }

    fn nothing(_: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
        Ok(())
    }

    fn anything(_: &dyn Query, _: &Asker, _: Target) -> bool {
        true
    }

    /// Thorin, Mountain-king's shape ("attach any number of target Equipment you control to target creature you control"): a
    /// slot of any number of targets before a slot of one, then an "up to one" slot.
    static SPECS: [TargetSpec; 3] = [
        up_to(TargetSpec::ANY_NUMBER, anything).labelled("any number"),
        target(anything).labelled("one"),
        up_to_one(anything).labelled("up to one"),
    ];
    static CARD: CardDef = CardDef {
        name: "Slot Order Test",
        abilities: &[triggered(when(EventMask::ZONE_CHANGE, never), nothing, "").targets(&SPECS)],
        ..CardDef::BLANK
    };

    fn labels(table: &CardTable, state: &GameState, item: &StackItem) -> Vec<&'static str> {
        (0..item.target_count as usize).map(|slot| slot_spec(table, state, item, slot).expect("a slot").0.label).collect()
    }

    /// CR 601.2c, 115.1d: each target is judged by the slot it was chosen for, wherever a slot of several targets stands in
    /// the list; the slot recorded with it (`StackItem::spec_of`) says which.
    #[test]
    fn a_slot_of_any_number_of_targets_may_come_before_a_slot_of_one() {
        let table = CardTable::new([&CARD]);
        let mut state = GameState::new(2, 0);
        let ability = AbilityRef { card: table.id_of(&CARD), index: 0 };
        let t = |n: u32| Target::Object(ObjectId(n));
        let item_of = |state: &mut GameState, targets: &[Target], of: &[u8]| {
            let mut item = crate::actions::stack_item(StackKind::Triggered, ObjectId(0), ability, PlayerId(0), &[]);
            state.set_item_targets(&mut item, targets, of, &[]);
            item
        };

        // Two for the first slot, one for the second, one for the third.
        let item = item_of(&mut state, &[t(1), t(2), t(3), t(4)], &[0, 0, 1, 2]);
        assert_eq!(labels(&table, &state, &item), ["any number", "any number", "one", "up to one"]);
        assert_eq!((state.spec_targets(&item, 0), state.spec_targets(&item, 1), state.spec_targets(&item, 2)), (0..2, 2..3, 3..4));

        // None for the first slot: the first target is the second slot's, not the first's.
        let item = item_of(&mut state, &[t(3)], &[1]);
        assert_eq!(labels(&table, &state, &item), ["one"]);
        assert_eq!((state.spec_targets(&item, 0), state.spec_targets(&item, 1), state.spec_targets(&item, 2)), (0..0, 0..1, 1..1));

        // Three for the first slot and the "up to one" left unchosen at the end, where no place is kept for it.
        let item = item_of(&mut state, &[t(1), t(2), t(5), t(3)], &[0, 0, 0, 1]);
        assert_eq!(labels(&table, &state, &item), ["any number", "any number", "any number", "one"]);
        assert_eq!(state.spec_targets(&item, 2), 4..4);
    }
}
