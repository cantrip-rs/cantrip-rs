//! Targets (CR 115, 601.2c): the candidates for a slot, whether the slots and modes can be filled, and choosing them.

use cantrip_api::*;

use crate::{Cx, R, Stop};
use crate::cast::payable::{ANNOUNCEMENT_BUDGET, Found, some_announcement};
use crate::resolve::announced_x;

/// The candidates for one target slot (CR 601.2c), in a stable order: players in turn order, then objects on the
/// battlefield, the stack and in graveyards.
/// No X has been announced (`Query::announced_x`): what some announcement could target.
pub fn target_candidates(cx: &Cx, asker: &Asker, spec: &TargetSpec) -> Vec<Target> {
    target_candidates_given(cx, asker, spec, &[], Target::None, None, None)
}

/// The candidates for a slot of a spell as if its gift were promised (`Query::gift_assumed`), without promising it.
fn target_candidates_if_promised(cx: &Cx, asker: &Asker, spec: &TargetSpec) -> Vec<Target> {
    candidates(cx, asker, spec, &[], Target::None, [u32::MAX; 2], None, None, true, None)
}

/// The candidates for a slot after the slots before it chose `earlier` (CR 601.2c); `slot_player` is the player the slot
/// is for when it is one for each opponent or player (`TargetSpec::is_for_each`), or the opponent who chooses a slot of an opponent's choice
/// (`StackItem::opponent_choosing`); `x` the X announced for the spell or ability they are for
/// (`resolve::announced_x`), none before it is.
pub fn target_candidates_given(
    cx: &Cx,
    asker: &Asker,
    spec: &TargetSpec,
    earlier: &[Target],
    subject: Target,
    slot_player: Option<PlayerId>,
    x: Option<u32>,
) -> Vec<Target> {
    candidates(cx, asker, spec, earlier, subject, [u32::MAX; 2], slot_player, x, false, None)
}

/// `target_candidates_given` with no X announced, judged by `text` (`resolve::Given::text`): a triggered ability's slots as it
/// is put on the stack with the words of the text that made it (`PendingTrigger::words`).
pub fn target_candidates_with_text(
    cx: &Cx,
    asker: &Asker,
    spec: &TargetSpec,
    earlier: &[Target],
    subject: Target,
    data: [u32; 2],
    slot_player: Option<PlayerId>,
    text: Option<(ObjectId, Words)>,
) -> Vec<Target> {
    candidates(cx, asker, spec, earlier, subject, data, slot_player, None, false, text)
}

/// The candidates for target `slot_player`'s slot of `item`, a spell or ability on the stack, after the slots before it chose
/// `earlier`, as its targets are changed or chosen anew (CR 115.7, 707.10c): judged by its own text - an ability's as it was
/// put on the stack (`resolve::item_text`, CR 113.7a) - with what it triggered on and the X it was announced with.
/// What a target must be only as the spell is cast (`TargetSpec::as_cast`) is not asked.
pub fn item_target_candidates(q: &dyn Query, asker: &Asker, spec: &TargetSpec, earlier: &[Target], item: &StackItem, slot_player: Option<PlayerId>) -> Vec<Target> {
    let data = crate::resolve::judged_data(q.state(), q.events(), item);
    let spec = TargetSpec { as_cast: None, ..*spec };
    candidates(q, asker, &spec, earlier, item.subject, data, slot_player, crate::resolve::announced_x(item), false, crate::resolve::item_text(item))
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn candidates(
    q: &dyn Query,
    asker: &Asker,
    spec: &TargetSpec,
    earlier: &[Target],
    subject: Target,
    data: [u32; 2],
    slot_player: Option<PlayerId>,
    x: Option<u32>,
    gift: bool,
    text: Option<(ObjectId, Words)>,
) -> Vec<Target> {
    let mut out = Vec::new();
    each_candidate(q, asker, spec, earlier, subject, data, slot_player, x, gift, text, &mut |t| {
        out.push(t);
        true
    });
    out
}

/// What a triggered ability being put on the stack triggered on (CR 603.3d), for the filters of its targets: the subject and data
/// of its event (`Query::event_subject`, `Query::event_data`) and the words of the text that made it (`PendingTrigger::words`).
#[derive(Clone, Copy)]
pub(crate) struct TriggeredOn {
    pub subject: Target,
    pub data: [u32; 2],
    pub text: Option<(ObjectId, Words)>,
}

impl TriggeredOn {
    /// A spell or an activated ability, which triggers on nothing.
    const NOTHING: TriggeredOn = TriggeredOn { subject: Target::None, data: [u32::MAX; 2], text: None };
}

/// Whether `spec` has at least `n` legal targets now, before X is announced (`target_candidates`): the candidates are looked
/// at only until the `n`th, as an offer asks only that a legal announcement exists (CR 601.2c).
fn has_candidates(cx: &Cx, asker: &Asker, spec: &TargetSpec, n: usize, on: &TriggeredOn) -> bool {
    if n == 0 {
        return true;
    }
    let mut found = 0;
    !each_candidate(cx, asker, spec, &[], on.subject, on.data, None, None, false, on.text, &mut |_| {
        found += 1;
        found < n
    })
}

/// Each distinct legal target of `spec` (`candidates`), in order, to `visit`, until it returns false: false when it stopped.
#[allow(clippy::too_many_arguments)]
fn each_candidate(
    q: &dyn Query,
    asker: &Asker,
    spec: &TargetSpec,
    earlier: &[Target],
    subject: Target,
    data: [u32; 2],
    slot_player: Option<PlayerId>,
    x: Option<u32>,
    gift: bool,
    text: Option<(ObjectId, Words)>,
    visit: &mut dyn FnMut(Target) -> bool,
) -> bool {
    // A slot of an opponent's choice before the opponent is decided (whether it has a legal choice at all): what any of
    // them could choose, each asked as the slot's opponent (CR 601.7a, 602.3a; `StackItem::opponent_choosing`).
    if spec.opponent_chooses && slot_player.is_none() {
        let opponents: Vec<PlayerId> = q.state().opponents(asker.controller).collect();
        let mut seen: Vec<Target> = Vec::new();
        for p in opponents {
            let going = each_candidate(q, asker, spec, earlier, subject, data, Some(p), x, gift, text, &mut |t| {
                if seen.contains(&t) {
                    return true;
                }
                seen.push(t);
                visit(t)
            });
            if !going {
                return false;
            }
        }
        return true;
    }
    let cx = &crate::resolve::Given { q, earlier, reads_earlier: Default::default(), subject, slot_player, gift, x, data, text, chosen: None, members: cantrip_state::Span::default() };
    each_target(q.state(), asker, |t| !((spec.filter)(cx, asker, t) && spec.as_cast.is_none_or(|allowed| allowed(cx, asker, t)) && cx.can_target(asker, t)) || visit(t))
}

/// Every object and player that may be a target at all of what `asker` is (CR 115.1, 115.5), whatever a slot asks for, in the order
/// `target_candidates` keeps, to `visit`, until it returns false: false when it stopped.
#[inline]
pub(crate) fn each_target(s: &GameState, asker: &Asker, mut visit: impl FnMut(Target) -> bool) -> bool {
    for p in s.seats() {
        if !visit(Target::Player(p)) {
            return false;
        }
    }
    let mut zones = vec![Zone::BATTLEFIELD, Zone::STACK];
    zones.extend(s.seats().map(Zone::graveyard));
    // Cards in exile are objects a spell or ability may target (CR 115.1, 400.2): "target exiled card with warp" (Blade of
    // the Swarm), "target face-up exiled card" (Pull from Eternity). A filter names the zone it reaches into.
    zones.extend(s.seats().map(Zone::exile));
    for zone in zones {
        for &id in s.zone(zone) {
            // A spell cannot target itself (CR 115.5); an ability may target its own source. A card being cast is a spell on
            // the stack by the time its targets are chosen (CR 601.2a, 601.2c), wherever it is as the cast is offered: a
            // card cast from a graveyard is no card in that graveyard for its own targets.
            if id == asker.source && (zone.is(ZoneKind::Stack) || asker.is_spell()) {
                continue;
            }
            if !visit(Target::Object(id)) {
                return false;
            }
        }
    }
    // Abilities on the stack (CR 115.1), oldest first.
    s.stack.iter().filter(|i| i.kind != StackKind::Spell).all(|item| visit(Target::Ability(item.serial)))
}

/// Whether the targets are announced with the action (a single slot for one target), rather than asked slot by
/// slot once the spell or ability has begun to be put on the stack, as the C# engine does for anything else. A slot an
/// opponent chooses the targets of (CR 601.7, 602.3) is asked of them then, and one chosen at random (`TargetSpec::at_random`)
/// is chosen by the game then.
pub fn targets_with_action(specs: &[TargetSpec]) -> bool {
    specs.len() == 1 && specs[0].max == 1 && !specs[0].opponent_chooses && !specs[0].at_random
}

/// Whether an activated ability's targets are announced with the action: one slot of one target, unless they wait for X
/// (`ActivatedDef::late_targets`, CR 601.2b-c by way of 602.2b) or are announced with their shares of a total
/// (`ActivatedDef::divide`, CR 601.2d).
pub(crate) fn targets_with_activation(def: &ActivatedDef) -> bool {
    !def.late_targets && def.divide.is_none() && targets_with_action(def.targets)
}

/// Whether every required slot has at least its minimum number of legal targets (CR 601.2c): fewer is no legal announcement, so the
/// spell or ability is not offered.
/// A slot whose targets together are judged (`TargetSpec::together`) needs that many the rule allows together, judged before X
/// is announced with its rule's `COUNTED` unread, so as large as any X could make it.
pub(crate) fn slots_satisfiable(cx: &Cx, asker: &Asker, specs: &[TargetSpec]) -> bool {
    slots_satisfiable_on(cx, asker, specs, &TriggeredOn::NOTHING)
}

/// `slots_satisfiable` for an ability that triggered `on` an event: a mode's one slot reads it, "target creature that player
/// controls" (CR 603.3d). Several slots, where one could read an earlier choice, are searched without it.
fn slots_satisfiable_on(cx: &Cx, asker: &Asker, specs: &[TargetSpec], on: &TriggeredOn) -> bool {
    // A slot for each opponent is several slots, each judged for its own opponent (`expand_specs`).
    let several = specs.len() > 1 || specs.iter().any(TargetSpec::is_for_each);
    if several && specs.iter().any(TargetSpec::required) {
        // Glyph of Delusion and Goblin Welder: a later slot may read the earlier choices. Asking each filter with
        // no earlier targets can both hide legal announcements and offer impossible ones. Reuse the ordered search.
        // This is before X: a COUNTED minimum may be zero, and a COUNTED maximum/together bound is not yet limited.
        // The payable-announcement search judges the actual X later. As there, exhausting the budget defers the
        // decision to announcement, rather than hiding a possibly legal action.
        let specs = specs.iter().map(|s| TargetSpec {
            min: if s.min == TargetSpec::COUNTED { 0 } else { s.min },
            ..*s
        }).collect();
        let mut budget = ANNOUNCEMENT_BUDGET;
        return some_announcement(cx, cx, asker, &[], &[specs], (u32::MAX, 0, false),
            &mut budget, &[], &|_, _| (), &mut |_| true) != Found::No;
    }
    specs.iter().all(|spec| {
        if !spec.required() {
            return true;
        }
        if spec.together.is_none() {
            has_candidates(cx, asker, spec, spec.min as usize, on)
        } else {
            let candidates = candidates(cx, asker, spec, &[], on.subject, on.data, None, None, false, on.text);
            select::first_targets(cx, spec.together.as_ref(), asker.controller, asker.source, &candidates, spec.min as usize).is_some()
        }
    })
}

/// Fills in an option's targets; false when a required slot has no candidate, so the option is not offered.
pub(crate) fn with_targets(cx: &Cx, asker: &Asker, specs: &[TargetSpec], option: &mut ActionOption) -> bool {
    if !targets_with_action(specs) {
        return slots_satisfiable(cx, asker, specs);
    }
    for spec in specs {
        // A target the rule of the slot's targets together refuses by itself is none (`TargetSpec::together`).
        let candidates = select::targets_allowed(cx, spec.together.as_slice(), asker.controller, asker.source, target_candidates(cx, asker, spec));
        if candidates.is_empty() && spec.required() {
            return false;
        }
        option.targets_required = option.targets_required.saturating_add(spec.max);
        option.targets_optional |= spec.min == 0;
        for c in candidates {
            if !option.target_candidates.contains(&c) {
                option.target_candidates.push(c);
            }
        }
    }
    true
}

/// The modes of `modal` that could be chosen now (CR 700.2a): those every one of whose target slots has a legal
/// target, or is optional.
pub(crate) fn eligible_modes(cx: &Cx, asker: &Asker, modal: &ModalDef) -> Vec<u8> {
    eligible_modes_on(cx, asker, modal, &TriggeredOn::NOTHING)
}

/// `eligible_modes` of a modal ability that triggered `on` an event (CR 603.3c-d): "target creature that player controls" has a
/// legal target only beside the player the event was about (Grenzo, Havoc Raiser).
pub(crate) fn eligible_modes_on(cx: &Cx, asker: &Asker, modal: &ModalDef, on: &TriggeredOn) -> Vec<u8> {
    (0..modal.modes.len() as u8)
        .filter(|&i| {
            slots_satisfiable_on(cx, asker, modal.modes[i as usize].targets, on)
                && modal.allowed.is_none_or(|allowed| allowed(cx, asker, i))
        })
        .collect()
}

/// Whether enough modes could be chosen for the spell or ability to be announced at all (CR 700.2a).
pub(crate) fn modes_possible(cx: &Cx, asker: &Asker, modal: &ModalDef) -> bool {
    // A modal counted in pawprints may choose none at all (CR 700.2i), so it can always be announced.
    if modal.pawprints > 0 {
        return true;
    }
    // A mode that may be chosen more than once is enough for any number (CR 700.2d).
    eligible_modes(cx, asker, modal).len() >= if modal.repeat { 1 } else { modal.min.max(1) as usize }
}

/// Whether a spell's targets are announced with the action: one slot of one target, on a spell that is not modal and
/// does not choose its target after its kicker or X (CR 601.2b-c), nor how many by its kicker.
pub(crate) fn targets_with_cast(cards: &CardTable, def: &'static CardDef) -> bool {
    let specs = cards.spell_targets_of(def);
    def.modal.is_none() && !def.late_targets && def.gift.is_none() && def.divide.is_none() && targets_with_action(specs) && specs[0].if_paid.is_none()
}

/// `targets_with_cast` of the card `card` cast as `def` by its way `way`, in the position as the cast begins: a spell whose
/// way gives it other targets than its own (`CardTable::targets_of_way`: awaken's land, CR 702.113b; cleave's wider words, CR
/// 702.148a) is asked for them slot by slot, whatever its own are; and one with {X} in its mana cost chooses its target after X (CR 601.2b-c) where the mana value X gives it (CR 202.3e) decides what it
/// may target (`layers::targeting_reads_mana_value`: Mistmeadow Skulk's protection). Nothing else announced before the targets
/// changes what a spell is (its mana value, colors or types): the face it is cast as is its way's. Nor are they while an effect says
/// what `player` must choose and a card spliced onto it could choose it (`target_demands::wait_for_splice`).
pub(crate) fn targets_with_way(cx: &Cx, player: PlayerId, card: CardId, def: &'static CardDef, way: u8) -> bool {
    cx.cards().targets_of_way(card, way).is_none()
        && targets_with_cast(cx.cards(), def)
        && !(def.cost.x > 0 && crate::layers::targeting_reads_mana_value(cx.cards(), cx.s(), &cx.g.log))
        && !crate::target_demands::wait_for_splice(cx, player, def)
}

/// Fills in a spell option's targets, or checks that its modes and targets could be announced: a modal spell needs
/// enough modes, one whose target waits on its kicker is offered if a target exists either way.
pub(crate) fn offer_spell(cx: &Cx, asker: &Asker, def: &'static CardDef, option: &mut ActionOption) -> bool {
    if let Some(modal) = def.modal {
        return modes_possible(cx, asker, modal);
    }
    let specs = cx.cards().spell_targets_of(def);
    // A gift is promised before the targets (CR 601.2b-c, 702.174m), so what may be targeted can depend on it: it is
    // offered if every required slot has a target without the gift, or with it.
    if def.late_targets || def.gift.is_some() || def.divide.is_some() {
        let met = |if_promised: bool| {
            specs.iter().all(|spec| {
                !spec.required()
                    || (if if_promised { target_candidates_if_promised(cx, asker, spec) } else { target_candidates(cx, asker, spec) }).len() >= spec.when_promised(if_promised).min as usize
            })
        };
        return def.has_kicker() || met(false) || (def.gift.is_some() && met(true));
    }
    // "If this spell was kicked, instead choose ..." (CR 702.33a, 601.2c): the targets wait for the kicker, and it may be
    // cast if it could be announced either unkicked or, with a kicker to pay, kicked.
    if (def.has_kicker() || def.optional_cost.is_some()) && specs.iter().any(|spec| spec.if_paid.is_some()) {
        return slots_satisfiable(cx, asker, specs) || slots_satisfiable(cx, asker, &specs.iter().map(|spec| spec.when_paid(1)).collect::<Vec<_>>());
    }
    with_targets(cx, asker, specs, option)
}

/// A slot whose targets together are judged (`TargetSpec::together`; CR 601.2c, 603.3d, 115.1), `counted` its count: the
/// candidates less any the rule refuses by itself, which no legal choice could include, and the rule with its numbers read
/// for the question (the core refuses an answer it does not call complete). A slot without one keeps its candidates and
/// asks nothing of them.
pub(crate) fn within_together(q: &dyn Query, asker: &Asker, spec: &TargetSpec, counted: u32, candidates: Vec<Target>) -> (Vec<Target>, Option<Part>) {
    if spec.together.is_none() {
        return (candidates, None);
    }
    let together = spec.together_at(counted);
    let kept = select::targets_allowed(q, together.as_slice(), asker.controller, asker.source, candidates);
    (kept, together)
}

/// Whether a slot judged by `together` has a legal choice of `least` targets among `candidates` (CR 601.2c): as many
/// candidates, and for a rule of its targets together, that many it allows together.
pub(crate) fn enough_together(q: &dyn Query, asker: &Asker, together: &Option<Part>, candidates: &[Target], least: u32) -> bool {
    candidates.len() >= least as usize
        && (together.is_none() || least == 0 || select::first_targets(q, together.as_ref(), asker.controller, asker.source, candidates, least as usize).is_some())
}

/// Whether a target can still be chosen for each of the slots `rest` after the targets `earlier` (CR 601.2c, 603.3d). A slot that is
/// not of exactly one target of the controller's own choice ends the search, taken as possible: it is judged as it is asked.
pub(crate) fn rest_can_be_chosen(rest: &[(TargetSpec, Option<PlayerId>, u8)], kicked: u32, counted: u32, earlier: &[Target], candidates: &dyn Fn(&TargetSpec, &[Target], Option<PlayerId>) -> Vec<Target>) -> bool {
    let Some(((spec, slot_player, _), rest)) = rest.split_first() else { return true };
    let spec = spec.when_paid(kicked);
    if spec.bounds(counted) != (1, 1) || spec.opponent_chooses {
        return true;
    }
    candidates(&spec, earlier, *slot_player).into_iter().any(|t| rest_can_be_chosen(rest, kicked, counted, &[earlier, &[t]].concat(), candidates))
}

/// How many times the optional additional cost of a spell as announced was paid, as `TargetSpec::when_paid` reads it: the
/// times kicked (CR 702.33a), or 1 if its `optional_cost` was paid (bargained, CR 702.166a).
pub(crate) fn optional_cost_paid(item: &StackItem) -> u32 {
    item.kicked.max(u32::from(item.paid > 0))
}

/// Each target slot's targets, asked in slot order (CR 601.2c), each a target of the slot's own (a player may be
/// chosen for two slots). A slot that chose nothing ("up to") keeps its place with `Target::None` among the slots, so
/// every target stays at the index of its slot (CR 601.2c, 115.1), as far as the last one that chose. Each target comes
/// with the index of the spec it was chosen for (`StackItem::spec_of`), so a slot of several targets may stand anywhere.
/// `x` is the X announced for the spell or ability (`resolve::announced_x`), which its filters read. `ability` is the ability
/// being announced, none for the spell `source` (`Asker::targeting`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn choose_slots(cx: &mut Cx, player: PlayerId, source: ObjectId, ability: Option<AbilityInstance>, specs: &[TargetSpec], counted: u32, paid: u32, x: Option<u32>, by: Option<Linked>) -> R<(Vec<Target>, Vec<u8>)> {
    choose_slots_after(cx, player, source, ability, specs, counted, paid, x, by, &[], 0)
}

/// `choose_slots` of slots numbered on from `first_spec`: those after a divided slot, whose targets are `earlier`, for the filters
/// that read them, or a spliced card's, whose filters read no other text's. What was chosen before them is set on the item.
#[allow(clippy::too_many_arguments)]
pub(crate) fn choose_slots_after(cx: &mut Cx, player: PlayerId, source: ObjectId, ability: Option<AbilityInstance>, specs: &[TargetSpec], counted: u32, paid: u32, x: Option<u32>, by: Option<Linked>, earlier: &[Target], first_spec: u8) -> R<(Vec<Target>, Vec<u8>)> {
    let asker = Asker::asking(source, player, ability.map_or(Asking::Spell, Asking::Ability), by);
    let slots = crate::resolve::expand_specs(cx.s(), player, specs);
    let mut targets = earlier.to_vec();
    let start = targets.len();
    let mut of = vec![0; start];
    let modes_opponent = cx.s().stack.last().and_then(|item| crate::resolve::modes_opponent(cx.cards(), cx.s(), item));
    for (spec, slot_player, at) in &slots {
        // CR 702.33a, 601.2c: "if this spell was kicked, instead choose ...", the kicker announced by now; CR 702.174a,
        // 601.2c: "if the gift was promised, instead choose ...", the gift announced before the targets (CR 702.174m).
        let spec = &spec.when_paid(paid).when_promised(ability.is_none() && cx.s().obj(source).gift.is_some());
        let before = targets.len();
        let own_player = *slot_player;
        'slot: loop {
            // "Of an opponent's choice" (CR 601.7, 602.3): the opponent who chooses is decided first, and the slot's filter asks
            // about them ("they control", Preacher).
            let slot_player = if spec.opponent_chooses { Some(opponent_choosing(cx, &asker, spec, &targets, counted, x)?) } else { slot_player.or(modes_opponent) };
            let candidates = target_candidates_given(cx, &asker, spec, &targets, Target::None, slot_player, x);
            let (mut candidates, together) = within_together(cx, &asker, spec, counted, candidates);
            let (mut least, most) = spec.bounds(counted);
            // Fewer legal targets than the slot's minimum is not a legal announcement (CR 601.2c, 602.2b): given up whole.
            if !enough_together(cx, &asker, &together, &candidates, least) {
                return Err(Stop::Cancel);
            }
            if candidates.is_empty() {
                if spec.required() {
                    return Err(Stop::Cancel);
                }
                break 'slot;
            }
            if most == 0 {
                break 'slot;
            }
            // A player who leaves the game as the slot is asked (CR 104.3a) takes what is theirs with them (CR 800.4a): whether
            // it can still be announced, and who chooses for it, is worked out again without them.
            if cx.concessions_here() {
                cx.still_casting()?;
                continue;
            }
            // "Chosen at random": the game chooses among the legal targets and no player is asked (`TargetSpec::at_random`). The
            // choice made, the action may no longer be taken back by its player (CR 734.1), who would else choose what to keep.
            if spec.at_random {
                let from = cx.g.log.len();
                let chosen = cx.choose_at_random(candidates.len());
                targets.push(candidates[chosen]);
                crate::takeback::paid(cx.g, from);
                break 'slot;
            }
            // What effects say must be among the targets their controller chooses (CR 601.2c): an "up to" slot may have none left.
            let obliged = if spec.opponent_chooses {
                None
            } else {
                crate::target_demands::narrow(cx, player, (first_spec + at, own_player), (&targets[start..], &of[start..]), &mut candidates, &mut least, most)
            };
            if candidates.is_empty() {
                break 'slot;
            }
            // No more than there are candidates to choose (CR 601.2c: each target is a different object or player).
            let count = most.min(cantrip_state::count_u32(candidates.len()));
            let ask = RequestKind::ChooseTarget { replacing: None, ability: None, label: spec.label, slot_player,
                source,
                purpose: Purpose::Targets,
                candidates,
                optional: least == 0,
                least: u32::from(least).min(count),
                count,
                // "Any number of targets" (CR 115.1d) is said so, not as "up to" the candidates there are.
                any_number: spec.is_any_number(),
                together,
                obliged,
            };
            // "Of an opponent's choice" (CR 601.7, 602.3): that opponent chooses them, and can't take back the controller's
            // announcement.
            let answer = if let Some(opponent) = slot_player.filter(|_| spec.opponent_chooses) {
                cx.ask_core(opponent, ask, false)?
            } else {
                cx.ask_core(player, ask, true)?
            };
            match answer {
                Answer::Targets(chosen) => targets.extend(chosen),
                _ => return Err(Stop::Cancel),
            }
            break;
        }
        if slots.len() > 1 && spec.max <= 1 && targets.len() == before {
            targets.push(Target::None);
        }
        of.resize(targets.len(), first_spec + at);
    }
    while targets.len() > start && targets.last() == Some(&Target::None) {
        targets.pop();
    }
    of.truncate(targets.len());
    Ok((targets.split_off(start), of.split_off(start)))
}

/// The opponent of the controller who chooses the targets of `spec`, a slot "of an opponent's choice" of the spell or
/// ability being announced (the top of the stack) (CR 601.7, 602.3): the one its controller already decided on for it, the
/// one opponent still in the game, or the one the controller decides on where there are more (CR 601.7a, 602.3a) - among
/// those the slot has a legal choice for, as no other makes a legal announcement (CR 601.2c). Kept with the item
/// (`StackItem::opponent_choosing`), where the slot's filter asks about them as its targets are judged again. One who has left
/// the game since chooses nothing, and another is decided on (CR 800.4g).
fn opponent_choosing(cx: &mut Cx, asker: &Asker, spec: &TargetSpec, earlier: &[Target], counted: u32, x: Option<u32>) -> R<PlayerId> {
    let decided = cx.s().stack.last().ok_or(Stop::Cancel)?.opponent_choosing;
    let able = |cx: &Cx, p: PlayerId| {
        let candidates = target_candidates_given(cx, asker, spec, earlier, Target::None, Some(p), x);
        let (candidates, together) = within_together(cx, asker, spec, counted, candidates);
        enough_together(cx, asker, &together, &candidates, spec.bounds(counted).0)
    };
    let Deciding::Opponent(chosen) = decide_opponent_choosing(cx, asker, decided, true, "chooses its targets", &able)? else { return Err(Stop::Cancel) };
    let top = cx.s().stack.len() - 1;
    let mut item = cx.s().stack[top];
    item.opponent_choosing = Some(chosen);
    cx.st().stack_set(top, item);
    Ok(chosen)
}

/// What deciding on the opponent who chooses a slot's targets came to (`decide_opponent_choosing`).
pub(crate) enum Deciding {
    Opponent(PlayerId),
    /// No opponent has a legal choice for the slot.
    Nobody,
    /// A player left the game as it was to be asked (CR 104.3a): what there is to choose is read again first. Only for a
    /// question that cannot be taken back.
    Again,
}

/// The opponent of `asker`'s controller who chooses a slot "of an opponent's choice" (CR 601.7a, 602.3a, 603.3d): `decided`
/// if they are still in the game, the one opponent left, or the one the controller picks among those `able` to choose for it.
/// `may_cancel` where the announcement can be taken back: a spell's or an activated ability's, not a triggered ability's. `verb` says
/// what they choose; the one who chooses a modal's modes is decided on the same way (CR 700.2e, `cast::announce::choose_modes`).
pub(crate) fn decide_opponent_choosing(cx: &mut Cx, asker: &Asker, decided: Option<PlayerId>, may_cancel: bool, verb: &'static str, able: &dyn Fn(&Cx, PlayerId) -> bool) -> R<Deciding> {
    if let Some(chosen) = decided
        && cx.s().in_game(chosen)
    {
        return Ok(Deciding::Opponent(chosen));
    }
    let opponents: Vec<PlayerId> = cx.s().opponents(asker.controller).collect();
    let candidates: Vec<PlayerId> = if opponents.len() > 1 { opponents.iter().copied().filter(|&p| able(cx, p)).collect() } else { opponents };
    match candidates.as_slice() {
        [] => Ok(Deciding::Nobody),
        [one] => Ok(Deciding::Opponent(*one)),
        _ if !may_cancel && cx.concessions_here() => Ok(Deciding::Again),
        _ => {
            let ask = RequestKind::ChoosePlayer { source: asker.source, candidates: candidates.clone(), verb, amount: 0, subject: None };
            match cx.ask_core(asker.controller, ask, may_cancel)? {
                Answer::Player(p) if candidates.contains(&p) => Ok(Deciding::Opponent(p)),
                _ => Err(Stop::Cancel),
            }
        }
    }
}

/// What asking a divided slot came to.
pub(crate) enum Divided {
    /// Nothing to ask or nothing chosen: a total of nothing, or an optional slot with no candidate or no target chosen.
    Skipped,
    /// The targets, and each one's share of the total.
    Chosen(Vec<Target>, Vec<u32>),
    /// A required slot with nothing to aim at (CR 601.2c).
    Impossible,
}

/// The total `item`, a spell or activated ability being announced, divides (CR 601.2d): from the X announced or the game
/// (`Divide::total_for`), or what its cost takes set it to (`PayRule::divides`), which it was announced with (`StackItem::counted`).
pub(crate) fn divided_total(q: &dyn Query, divide: Divide, asker: &Asker, item: &StackItem) -> u32 {
    let by_cost = item.kind == StackKind::Activated && matches!(q.card_table().ability(item.ability), AbilityDef::Activated(def) if def.cost.parts.sets_division());
    divide.total_for(q, asker, if by_cost { item.counted } else { item.x })
}

/// The targets of a spell or activated ability being announced (the top of the stack) whose first slot divides a total
/// (CR 601.2c-d, 602.2b): the total read as the division is announced, the slot's targets and their shares in one question,
/// then the slots after it, which keep their own numbers and may reuse a target of the divided slot (CR 115.3). Set on the
/// item, and returned with the slot each target is of.
#[allow(clippy::too_many_arguments)]
pub(crate) fn announce_divided(cx: &mut Cx, player: PlayerId, source: ObjectId, spell: bool, divide: Divide, specs: &[TargetSpec], item: &StackItem, counted: u32, by: Option<Linked>) -> R<(Vec<Target>, Vec<u8>)> {
    let x = announced_x(item);
    let ability = (!spell).then_some(AbilityInstance { ability: item.ability, acquisition: item.instance });
    let total = divided_total(&*cx, divide, &Asker::asking(source, player, ability.map_or(Asking::Spell, Asking::Ability), by), item);
    let mut targets = Vec::new();
    match ask_divided(cx, player, source, ability, &specs[0], total, false, x, true, by, None)? {
        Divided::Chosen(chosen, shares) => {
            targets = chosen;
            set_item_targets(cx, &targets, &[]);
            set_item_shares(cx, &shares);
        }
        Divided::Skipped => {}
        // A total that needs a target and has none to give it, or none to give one, is not a legal announcement.
        Divided::Impossible => return Err(Stop::Cancel),
    }
    let mut of = vec![0; targets.len()];
    let (later, later_of) = choose_slots_after(cx, player, source, ability, &specs[1..], counted, optional_cost_paid(item), x, by, &targets, 1)?;
    targets.extend(later);
    of.extend(later_of);
    set_item_targets(cx, &targets, &of);
    Ok((targets, of))
}

/// A divided spell's or ability's slots as a total of `total` lets them be announced: the first slot, the divided one, has
/// no more targets than the total can give at least one each (CR 601.2d). A total of nothing has no target to give
/// anything, so a slot that requires one can't be announced with it: none.
pub(crate) fn divided_slots(specs: &[TargetSpec], total: u32) -> Option<Vec<TargetSpec>> {
    let mut slots = specs.to_vec();
    if let Some(first) = slots.first_mut() {
        if total == 0 && first.required() {
            return None;
        }
        first.max = first.max.min(total);
    }
    Some(slots)
}

/// Whether activating an ability that divides a total could be announced (CR 601.2c-d by way of 602.2b): its required slots
/// have targets, and, where the total is read now and not from an X yet to be announced, it has something to give a target
/// its slot requires, or its cost could set one that has (`PayRule::divides`). An X, or a choice of what pays the cost, that comes
/// to too little is taken back as it is announced.
pub(crate) fn divided_activation_possible(cx: &Cx, asker: &Asker, def: &ActivatedDef, divide: Divide) -> bool {
    if def.cost.parts.sets_division() {
        return slots_satisfiable(cx, asker, def.targets) && crate::cast::cost::can_set_division(cx, *asker, &def.cost);
    }
    let announces_x = def.cost.mana.x > 0 || def.cost.parts.has_x() || !def.cost_choice.is_empty();
    slots_satisfiable(cx, asker, def.targets)
        && (announces_x || !def.targets.first().is_some_and(TargetSpec::required) || divide.total_for(cx, asker, 0) > 0)
}

/// Asks for the targets of a slot that divides a total among them, and each target's share (CR 601.2d), in one
/// question, as the C# engine does: a total of nothing is not asked, and is no legal announcement of a slot that requires
/// a target, each of which must receive at least one; with no candidate an optional slot takes no target. With `up_to` the
/// shares may add up to less than the total (`TriggeredDef::divide_up_to`). `may_cancel` is
/// for a spell or ability still being announced; `x` is the X announced for it (`resolve::announced_x`); `ability` the
/// ability it is, none for the spell `source` (`Asker::targeting`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn ask_divided(cx: &mut Cx, player: PlayerId, source: ObjectId, ability: Option<AbilityInstance>, spec: &TargetSpec, total: u32, up_to: bool, x: Option<u32>, may_cancel: bool, by: Option<Linked>, trigger: Option<(AbilityRef, Words)>) -> R<Divided> {
    if total == 0 {
        return Ok(if spec.required() { Divided::Impossible } else { Divided::Skipped });
    }
    let asker = Asker::asking(source, player, ability.map_or(Asking::Spell, Asking::Ability), by);
    let mut candidates = target_candidates_given(cx, &asker, spec, &[], Target::None, None, x);
    if candidates.is_empty() {
        return Ok(if spec.min == 0 { Divided::Skipped } else { Divided::Impossible });
    }
    // 0 is no limit but the candidates: a slot counted by X (the total divided is X too) or of any number of targets.
    let max_targets = if spec.max >= TargetSpec::ANY_NUMBER { 0 } else { spec.max };
    // What effects say must be among the targets of a spell or an activated ability (CR 601.2c), not of a triggered ability.
    let mut least = u32::from(spec.min > 0);
    let obliged = if may_cancel { crate::target_demands::narrow(cx, player, (0, None), (&[], &[]), &mut candidates, &mut least, spec.max.min(total)) } else { None };
    if candidates.is_empty() {
        return Ok(Divided::Skipped);
    }
    let ask = RequestKind::ChooseDividedTargets { source, candidates, total, up_to, max_targets, optional: least == 0, trigger, obliged };
    match cx.ask_core(player, ask, may_cancel)? {
        Answer::Divided(shares) if shares.is_empty() => Ok(Divided::Skipped),
        Answer::Divided(shares) => Ok(Divided::Chosen(
            shares.iter().map(|s| s.0).collect(),
            shares.iter().map(|s| s.1).collect(),
        )),
        _ => Err(Stop::Cancel),
    }
}

/// Records the shares chosen for the item being announced, the top of the stack.
fn set_item_shares(cx: &mut Cx, shares: &[u32]) {
    let at = cx.s().stack.len() - 1;
    let mut with = cx.s().stack[at];
    cx.st().set_item_shares(&mut with, shares);
    cx.st().stack_set(at, with);
}

/// Records the targets chosen for the item being announced, the top of the stack, each with the spec it was chosen for
/// (`StackItem::spec_of`; none given is the first, a lone slot's) and the player it is for (`StackItem::slot_players`).
pub(crate) fn set_item_targets(cx: &mut Cx, targets: &[Target], of: &[u8]) {
    let at = cx.s().stack.len() - 1;
    let mut with = cx.s().stack[at];
    let shares = cx.s().shares(&with).to_vec();
    cx.st().set_item_targets(&mut with, targets, of, &shares);
    let players = crate::resolve::slot_players_as_chosen(cx.cards(), cx.s(), &with);
    cx.st().set_slot_players(&mut with, &players);
    cx.st().stack_set(at, with);
}

/// The target slots of the chosen modes, in printed order (CR 700.2c).
pub(crate) fn mode_specs(modal: &ModalDef, mask: u32) -> Vec<TargetSpec> {
    let mut specs = Vec::new();
    for (i, mode) in modal.modes.iter().enumerate() {
        for _ in 0..modal.times(mask, i) {
            specs.extend_from_slice(mode.targets);
        }
    }
    specs
}
