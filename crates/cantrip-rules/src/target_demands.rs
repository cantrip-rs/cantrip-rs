//! What an effect says must be chosen as a target (CR 601.2c, by way of 602.2b for an ability): "while an opponent is choosing
//! targets as part of casting a spell they control or activating an ability they control, that player must choose at least one
//! Flagbearer on the battlefield if able" (`CardDef::target_demands`).
//!
//! "The player chooses targets so that they obey the maximum possible number of such effects without violating any rules or
//! effects that say that an object or player can't be chosen as a target." That is asked of the whole announcement, not of one
//! slot: a creature that is no Flagbearer may be chosen first while a later slot can still take one, and the last slot that
//! can has to. How many targets each slot of a variable number has is announced before the targets are (CR 601.2c), and the
//! demand speaks of the choosing: an announcement is legal if no other with as many targets in each slot obeys more demands
//! (`Announcement::acceptable`, the one place that says so).
//!
//! Only the targets the spell's or ability's controller chooses as they cast or activate it are held to it: not a slot of an
//! opponent's choice or one chosen at random, not a triggered ability's, a copy's new targets nor changed ones (CR 115.7, the
//! rulings of Coalition Honor Guard). So the callers are the announcement (`targets::choose_slots`, `targets::ask_divided`), the
//! targets offered with an action (`narrow_options`) and what judges an answer to the announcement's questions (`verdict`).

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use cantrip_api::*;
use cantrip_state::Obliged;

use crate::resolve::Given;
use crate::static_rules::RuleText;
use crate::targets::{each_target, within_together};
use crate::activate::activated;
use crate::cast::as_cast::cast_face;
use crate::{Cx, Game};

/// A demand on the targets a player is choosing, of one effect or of `weight` that any same object obeys.
pub(crate) struct Demand {
    /// The permanents one of which must be among the targets.
    objects: Vec<ObjectId>,
    weight: u32,
    words: &'static str,
}

/// What the static abilities on the battlefield demand of the targets `player` chooses for a spell or an activated ability they
/// control: those of the permanents an opponent of theirs controls (CR 102.2). Empty, so unallocated, in nearly every game.
pub(crate) fn demands(q: &dyn Query, player: PlayerId) -> Vec<Demand> {
    let (cards, s) = (q.card_table(), q.state());
    let mut found: Vec<Demand> = Vec::new();
    for id in crate::layers::rule_sources(cards, s, RuleList::TargetDemands.bit(), false) {
        if !s.opponents(q.controller(id)).any(|p| p == player) || q.lost_all_abilities(id) {
            continue;
        }
        for (card, by) in cards.texts_linked(s, id) {
            let text = RuleText::of(q, id, card, by);
            for (k, demand) in text.def.target_demands.iter().enumerate() {
                let asker = text.asker(q, RuleList::TargetDemands, k);
                let objects: Vec<ObjectId> = s.battlefield().iter().copied().filter(|&o| (demand.among)(q, &asker, o)).collect();
                if objects.is_empty() {
                    continue;
                }
                match found.iter_mut().find(|d| d.objects == objects) {
                    Some(same) => same.weight += 1,
                    None => found.push(Demand { objects, weight: 1, words: demand.words }),
                }
            }
        }
    }
    found
}

/// The demands `target` obeys, a bit each.
fn obeyed_by(demands: &[Demand], target: Target) -> u64 {
    let Target::Object(id) = target else { return 0 };
    demands.iter().enumerate().filter(|(_, d)| d.objects.contains(&id)).fold(0, |set, (i, _)| set | 1 << i)
}

/// How many effects the demands of `set` are of.
fn weight(demands: &[Demand], set: u64) -> u32 {
    demands.iter().enumerate().filter(|(i, _)| set & (1 << i) != 0).map(|(_, d)| d.weight).sum()
}

/// One slot of the announcement: its spec as announced (`TargetSpec::when_paid`, `when_promised`), the opponent it is for, the
/// segment it is of - the spell's or ability's own text, then each spliced card's -, its spec's number (`StackItem::spec_of`),
/// and whether it keeps its place with `Target::None` when it chose nothing (`targets::choose_slots`).
struct Slot {
    spec: TargetSpec,
    player: Option<PlayerId>,
    segment: usize,
    at: u8,
    padded: bool,
}

impl Slot {
    /// Whether the controller doesn't choose its targets, so that no demand on their choice reaches it.
    fn free(&self) -> bool {
        self.spec.opponent_chooses || self.spec.at_random
    }
}

/// What a slot could take: its candidates with those the rule of its targets together refuses alone left out, and that rule.
struct Takes {
    targets: Vec<Target>,
    part: Option<Part>,
    /// How many targets some earlier choice could give it, at most.
    possible: usize,
    /// Whether that turned on what the earlier slots chose.
    reads: bool,
}

/// The targets of a spell or activated ability on the stack as they are being announced (CR 601.2c): every slot of it, and the
/// demands on their choice. `chosen` is, throughout, what each slot from the first chose.
struct Announcement<'a> {
    q: &'a dyn Query,
    asker: Asker,
    /// The words an ability's targets are judged by (`resolve::item_text`).
    text: Option<(ObjectId, Words)>,
    slots: Vec<Slot>,
    opponent: Option<PlayerId>,
    counted: u32,
    x: Option<u32>,
    gift: bool,
    demands: &'a [Demand],
    /// Every set of the demands, the one of the most effects first, with how many that is.
    sets: Vec<(u32, u64)>,
    /// What each slot takes, where it turns on no earlier choice.
    known: RefCell<Vec<Option<Rc<Takes>>>>,
    /// The most effects an announcement with these numbers of targets obeys (`most`). One announcement is judged from one point of its
    /// choosing, so what its slots of no choice of the controller's took is the same whenever it is asked.
    mosts: RefCell<HashMap<Vec<usize>, Option<u32>>>,
}

impl<'a> Announcement<'a> {
    /// The announcement of `item`, the top of the stack: its own slots (`resolve::own_specs`), the first with no more targets
    /// than the total it divides can give one each (CR 601.2d), and those of each card spliced onto it (CR 702.47d).
    fn of(q: &'a dyn Query, item: &StackItem, demands: &'a [Demand]) -> Announcement<'a> {
        let (cards, s) = (q.card_table(), q.state());
        let asker = crate::resolve::item_targeting_asker(q, item);
        let spell = item.kind == StackKind::Spell;
        let (paid, gift) = (if spell { crate::targets::optional_cost_paid(item) } else { 0 }, spell && s.obj(item.object).gift.is_some());
        let mut segments = vec![crate::resolve::own_specs(cards, s, item).into_owned()];
        segments.extend(crate::resolve::spliced(s, item).into_iter().map(|card| cards.get(card).spell_targets().to_vec()));
        let divided = crate::resolve::divide_of(cards, s, item).filter(|_| !segments[0].is_empty());
        let (mut slots, mut first): (Vec<Slot>, usize) = (Vec::new(), 0);
        for (segment, specs) in segments.iter().enumerate() {
            let expanded = crate::resolve::expand_specs(s, item.controller, specs);
            // A divided slot is announced by itself, before the others of its text (`targets::announce_divided`).
            let alone = usize::from(segment == 0 && divided.is_some());
            let several = expanded.len() - alone > 1;
            for (n, (spec, player, at)) in expanded.into_iter().enumerate() {
                let mut spec = spec.when_paid(paid).when_promised(gift);
                if n < alone
                    && let Some(divide) = divided
                {
                    spec.max = spec.max.min(crate::targets::divided_total(q, divide, &asker, item));
                    spec.min = spec.min.min(spec.max);
                }
                slots.push(Slot { spec, player, segment, at: (first + usize::from(at)) as u8, padded: n >= alone && several && spec.max <= 1 });
            }
            first += specs.len();
        }
        let mut sets: Vec<(u32, u64)> = (0..1u64 << demands.len()).map(|set| (weight(demands, set), set)).collect();
        sets.sort_by_key(|&(weight, _)| std::cmp::Reverse(weight));
        let known = RefCell::new(slots.iter().map(|_| None).collect());
        let opponent = crate::resolve::modes_opponent(cards, s, item);
        Announcement { q, asker, text: crate::resolve::item_text(item), slots, opponent, counted: item.counted, x: crate::resolve::announced_x(item), gift, demands, sets, known, mosts: RefCell::default() }
    }

    /// Every demand.
    fn all(&self) -> u64 {
        self.sets.iter().fold(0, |all, &(_, set)| all | set)
    }

    /// The demands the targets `chosen` obey, those a slot of no choice of the controller's took aside.
    fn obeyed(&self, chosen: &[Vec<Target>]) -> u64 {
        chosen.iter().zip(&self.slots).filter(|(_, slot)| !slot.free()).flat_map(|(targets, _)| targets).fold(0, |set, &t| set | obeyed_by(self.demands, t))
    }

    /// What the slots before `at` of its text chose, as its filter reads them (`targets::choose_slots`); one not chosen yet, as
    /// one that chose nothing.
    fn earlier(&self, at: usize, chosen: &[Vec<Target>]) -> Vec<Target> {
        let mut earlier = Vec::new();
        for (j, slot) in self.slots[..at].iter().enumerate().filter(|(_, slot)| slot.segment == self.slots[at].segment) {
            match chosen.get(j) {
                Some(targets) if !targets.is_empty() => earlier.extend(targets),
                _ if slot.padded => earlier.push(Target::None),
                _ => {}
            }
        }
        earlier
    }

    /// Whether the slot `at` takes `target` after `earlier`, and whether that turned on them.
    fn takes_one(&self, at: usize, earlier: &[Target], target: Target) -> (bool, bool) {
        let slot = &self.slots[at];
        let opponents: Vec<Option<PlayerId>> = match slot.player.or(self.opponent) {
            None if slot.spec.opponent_chooses => self.q.state().opponents(self.asker.controller).map(Some).collect(),
            player => vec![player],
        };
        let read = Cell::new(false);
        let takes = opponents.into_iter().any(|slot_player| {
            let given = Given { earlier, slot_player, gift: self.gift, x: self.x, reads_earlier: Cell::new(false), ..Given::worded(self.q, self.text) };
            let takes = (slot.spec.filter)(&given, &self.asker, target);
            // One that can't be its target (shroud, hexproof, protection) can't be whatever the earlier slots chose.
            let reads = given.reads_earlier.get();
            let can = (takes || reads) && given.can_target(&self.asker, target);
            read.set(read.get() || reads && can);
            takes && can
        });
        (takes, read.get())
    }

    /// What the slot `at` takes after `chosen`.
    fn takes(&self, at: usize, chosen: &[Vec<Target>]) -> Rc<Takes> {
        if let Some(known) = &self.known.borrow()[at] {
            return known.clone();
        }
        let earlier = self.earlier(at, chosen);
        let (mut targets, mut possible, mut reads) = (Vec::new(), 0, false);
        each_target(self.q.state(), &self.asker, |t| {
            let (takes, read) = self.takes_one(at, &earlier, t);
            if takes {
                targets.push(t);
            }
            possible += usize::from(takes || read);
            reads |= read;
            true
        });
        let (targets, part) = within_together(self.q, &self.asker, &self.slots[at].spec, self.counted, targets);
        let takes = Rc::new(Takes { targets, part, possible, reads });
        if !reads {
            self.known.borrow_mut()[at] = Some(takes.clone());
        }
        takes
    }

    /// Whether some choice of the slots before it that are still to choose could let the slot `at` take a target that obeys the
    /// demand `demand`: exact where none of them is.
    fn could_obey(&self, at: usize, chosen: &[Vec<Target>], demand: usize) -> bool {
        let known = self.known.borrow()[at].clone();
        let earlier = self.earlier(at, chosen);
        !self.slots[at].free()
            && self.demands[demand].objects.iter().any(|&id| match &known {
                Some(takes) => takes.targets.contains(&Target::Object(id)),
                None => {
                    let (takes, read) = self.takes_one(at, &earlier, Target::Object(id));
                    takes || read && at > chosen.len()
                }
            })
    }

    /// How many targets the slot `at` may have: no fewer than the first, no more than the second (CR 601.2c).
    fn numbers(&self, at: usize, there_are: usize) -> (usize, usize) {
        let (least, most) = self.slots[at].spec.bounds(self.counted);
        (least as usize, (most as usize).min(there_are))
    }

    /// Whether a slot of its text after `at` reads what the slots before it chose, so that it matters which targets `at` takes and
    /// not only which demands they obey.
    fn read_after(&self, at: usize, chosen: &[Vec<Target>]) -> bool {
        (at + 1..self.slots.len()).any(|j| self.slots[j].segment == self.slots[at].segment && self.takes(j, chosen).reads)
    }

    /// Whether the slots after `chosen` can be chosen so that the targets they add obey every demand of `need`: with as many in each
    /// slot as `numbers` says, where it is given. `fixed` is what a slot of no choice of the controller's took, where it has.
    fn completes(&self, chosen: &mut Vec<Vec<Target>>, numbers: Option<&[usize]>, need: u64, fixed: &[Vec<Target>]) -> bool {
        let at = chosen.len();
        let Some(slot) = self.slots.get(at) else { return need == 0 };
        // A demand no slot left could obey, whatever is chosen before it, ends the search here.
        let open = |j: usize| numbers.is_none_or(|n| n[j] > 0);
        if (0..self.demands.len()).any(|d| need & (1 << d) != 0 && !(at..self.slots.len()).any(|j| open(j) && self.could_obey(j, chosen, d))) {
            return false;
        }
        if slot.free()
            && let Some(took) = fixed.get(at)
        {
            chosen.push(took.clone());
            let found = self.completes(chosen, numbers, need, fixed);
            chosen.pop();
            return found;
        }
        let takes = self.takes(at, chosen);
        let (mut least, mut most) = self.numbers(at, takes.targets.len());
        if let Some(numbers) = numbers {
            (least, most) = (least.max(numbers[at]), most.min(numbers[at]));
        }
        if least > most {
            return false;
        }
        let each = self.read_after(at, chosen);
        let here = if slot.free() { 0 } else { need };
        (least..=most).any(|n| {
            self.choices(&takes, n, &[], here, each, &mut |targets| {
                let obeyed = if slot.free() { 0 } else { targets.iter().fold(0, |set, &t| set | obeyed_by(self.demands, t)) };
                chosen.push(targets.to_vec());
                let found = self.completes(chosen, numbers, need & !obeyed, fixed);
                chosen.pop();
                found
            })
        })
    }

    /// Choices of `n` of the targets a slot `takes`, `base` among them, that its rule of them together allows, handed to `f` until it
    /// says to stop; whether it did. With `each`, every one. Otherwise only what they obey matters: one for each set of the demands
    /// of `need` that some choice obeys.
    fn choices(&self, takes: &Takes, n: usize, base: &[Target], need: u64, each: bool, f: &mut dyn FnMut(&[Target]) -> bool) -> bool {
        if each {
            // Those that obey a demand first, which is what the callers look for.
            let mut order = takes.targets.clone();
            order.sort_by_key(|&t| obeyed_by(self.demands, t) == 0);
            return self.each_choice(takes, &order, n, &mut base.to_vec(), f);
        }
        let here = need & takes.targets.iter().fold(0, |set, &t| set | obeyed_by(self.demands, t));
        let had = base.iter().fold(0, |set, &t| set | obeyed_by(self.demands, t));
        let mut set = here;
        loop {
            if let Some(choice) = self.one_choice(takes, n, &mut base.to_vec(), set & !had)
                && f(&choice)
            {
                return true;
            }
            if set == 0 {
                return false;
            }
            set = (set - 1) & here;
        }
    }

    /// Which of the targets a slot `takes` may be added to `selected`, by the rule of its targets together.
    fn addable(&self, takes: &Takes, selected: &[Target]) -> Vec<Target> {
        let judged = select::judge_targets(self.q, takes.part.as_slice(), self.asker.controller, self.asker.source, &takes.targets, selected);
        judged.addable.ones().map(|i| takes.targets[i]).collect()
    }

    /// Every choice of `n` targets that has `selected`, adding those of `order` in turn (`choices`).
    fn each_choice(&self, takes: &Takes, order: &[Target], n: usize, selected: &mut Vec<Target>, f: &mut dyn FnMut(&[Target]) -> bool) -> bool {
        if selected.len() >= n {
            return selected.len() == n && f(selected);
        }
        let addable = self.addable(takes, selected);
        order.iter().enumerate().any(|(i, t)| {
            selected.len() + order.len() - i >= n && addable.contains(t) && {
                selected.push(*t);
                let stopped = self.each_choice(takes, &order[i + 1..], n, selected, f);
                selected.pop();
                stopped
            }
        })
    }

    /// Some choice of `n` targets that has `selected` and obeys every demand of `need` besides.
    fn one_choice(&self, takes: &Takes, n: usize, selected: &mut Vec<Target>, need: u64) -> Option<Vec<Target>> {
        if selected.len() > n {
            return None;
        }
        let addable = self.addable(takes, selected);
        let mut open = addable;
        if need != 0 {
            let demand = 1 << need.trailing_zeros();
            open.retain(|&t| obeyed_by(self.demands, t) & demand != 0);
        } else if selected.len() == n {
            return Some(selected.clone());
        } else if takes.part.is_none() {
            let more = open.get(..n - selected.len())?;
            return Some([selected, more].concat());
        } else {
            // One of the largest sets the rule allows among these is no smaller than any that has `selected`, so where it is
            // too small there is none; and it is one where it has them (`select::first_targets`).
            let among: Vec<Target> = selected.iter().chain(&open).copied().collect();
            let found = select::first_targets(self.q, takes.part.as_ref(), self.asker.controller, self.asker.source, &among, n)?;
            if selected.iter().all(|t| found.contains(t)) {
                return Some(found);
            }
        }
        open.into_iter().find_map(|t| {
            selected.push(t);
            let found = self.one_choice(takes, n, selected, need & !obeyed_by(self.demands, t));
            selected.pop();
            found
        })
    }

    /// Whether the slots after `chosen` can be chosen so that the whole announcement is legal (CR 601.2c): no other with as many
    /// targets in each slot obeys more effects that say what must be chosen.
    fn acceptable(&self, chosen: &[Vec<Target>]) -> bool {
        let owed = self.all() & !self.obeyed(chosen);
        if self.completes(&mut chosen.to_vec(), None, owed, &[]) {
            return true;
        }
        self.each_numbers(&mut chosen.iter().map(Vec::len).collect(), chosen, &mut |numbers| {
            // What this one can come to first: numbers it can't have are not looked for among every other announcement.
            let ours = self.sets.iter().find(|&&(_, set)| self.completes(&mut chosen.to_vec(), Some(numbers), set & owed, &[]));
            ours.is_some_and(|&(ours, _)| self.most(numbers, chosen) == Some(ours))
        })
    }

    /// The most effects any announcement with `numbers` of targets obeys, where there is one: those of `chosen` that slots of no
    /// choice of the controller's took stay as they are.
    fn most(&self, numbers: &[usize], chosen: &[Vec<Target>]) -> Option<u32> {
        if let Some(&most) = self.mosts.borrow().get(numbers) {
            return most;
        }
        let most = self.sets.iter().find(|&&(_, set)| self.completes(&mut Vec::new(), Some(numbers), set, chosen)).map(|&(most, _)| most);
        self.mosts.borrow_mut().insert(numbers.to_vec(), most);
        most
    }

    /// Every number of targets each slot could have, those of the slots after `chosen` added to `numbers`, handed to `f` until it
    /// says to stop; whether it did.
    fn each_numbers(&self, numbers: &mut Vec<usize>, chosen: &[Vec<Target>], f: &mut dyn FnMut(&[usize]) -> bool) -> bool {
        let at = numbers.len();
        if at == self.slots.len() {
            return f(numbers);
        }
        let (least, most) = self.numbers(at, self.takes(at, chosen).possible);
        (least..=most).any(|n| {
            numbers.push(n);
            let stopped = self.each_numbers(numbers, chosen, f);
            numbers.pop();
            stopped
        })
    }

    /// Whether the slot after `before`, with the targets `selected` chosen so far, can be given targets that are acceptable, these
    /// among them.
    fn extends(&self, before: &[Vec<Target>], selected: &[Target]) -> bool {
        let at = before.len();
        let takes = self.takes(at, before);
        let (least, most) = self.numbers(at, takes.targets.len());
        let each = self.read_after(at, before);
        (least.max(selected.len())..=most).any(|n| self.choices(&takes, n, selected, self.all(), each, &mut |targets| self.with(before, targets)))
    }

    /// Whether `targets` are acceptable for the slot after `before`.
    fn with(&self, before: &[Vec<Target>], targets: &[Target]) -> bool {
        self.acceptable(&[before, &[targets.to_vec()]].concat())
    }
}

/// What each of `slots` chose, of `targets`, each with the number of the spec it was chosen for (`StackItem::spec_of`): an "up to" that
/// chose nothing none.
fn chosen_by(slots: &[Slot], targets: &[(Target, u8)]) -> Vec<Vec<Target>> {
    let of = |(n, slot): (usize, &Slot)| {
        let its = targets.iter().filter(|&&(_, at)| at == slot.at).map(|&(t, _)| t);
        // One slot for each opponent or player holds its place among theirs (`resolve::expand_specs`).
        let nth = slots[..n].iter().filter(|other| other.at == slot.at).count();
        let its: Vec<Target> = if slot.player.is_some() { its.skip(nth).take(1).collect() } else { its.collect() };
        its.into_iter().filter(|&t| t != Target::None).collect()
    };
    slots.iter().enumerate().map(of).collect()
}

/// A slot's question as the demands on its controller's choice leave it: `candidates` those some legal announcement has, `least`
/// 1 where one of none is no longer possible, and, for a slot of several targets, what tells which sets of them are answers. The slot is
/// the one of the spec `at`, for the opponent `slot_player`, of the top of the stack; `chosen` and `of` what the slots before it of its
/// text chose, those of the texts before being the item's.
pub(crate) fn narrow(cx: &Cx, player: PlayerId, (at, slot_player): (u8, Option<PlayerId>), (chosen, of): (&[Target], &[u8]), candidates: &mut Vec<Target>, least: &mut u32, most: u32) -> Option<Box<Obliged>> {
    let demands = demands(cx, player);
    if demands.is_empty() {
        return None;
    }
    let item = *cx.s().stack.last()?;
    let announcement = Announcement::of(cx, &item, &demands);
    let slots = &announcement.slots;
    let now = slots.iter().position(|slot| slot.at == at && slot.player == slot_player)?;
    let first = of.first().copied().unwrap_or(at);
    let earlier = cx.s().targets(&item).iter().copied().zip(cx.s().spec_of(&item).iter().copied()).filter(|&(_, spec)| spec < first);
    let targets: Vec<(Target, u8)> = earlier.chain(chosen.iter().copied().zip(of.iter().copied())).collect();
    let before = chosen_by(&slots[..now], &targets);
    let owed = announcement.all() & !announcement.obeyed(&before);
    let open = |d: usize| owed & (1 << d) != 0 && (now..slots.len()).any(|j| announcement.could_obey(j, &before, d));
    if !(0..demands.len()).any(open) {
        return None;
    }
    let none = *least == 0 && announcement.with(&before, &[]);
    let kept: Vec<Target> = candidates.iter().copied().filter(|&t| announcement.extends(&before, &[t])).collect();
    // No legal announcement at all goes on from here, demand or no demand: it is given up as it would be without one.
    if kept.is_empty() && !none {
        return None;
    }
    *candidates = kept;
    if !none {
        *least = (*least).max(1);
    }
    (most.min(cantrip_state::count_u32(candidates.len())) > 1).then(|| Box::new(Obliged { words: demands[owed.trailing_zeros() as usize].words, chosen: before }))
}

/// What the demands on the targets of `request`, a question of an announcement, say of `selected` of its candidates: whether they
/// are acceptable, and which may be added to them so that they still can be. `None` for a question under none. The numbers
/// the slot takes and the rule of its targets together are the caller's to judge (`validate`).
pub(crate) fn verdict(game: &Game, request: &Request, selected: &[Target]) -> Option<Verdict> {
    let (RequestKind::ChooseTarget { obliged: Some(obliged), candidates, .. } | RequestKind::ChooseDividedTargets { obliged: Some(obliged), candidates, .. }) = &request.kind else {
        return None;
    };
    let demands = demands(game, request.player);
    let open = |i: usize| !selected.contains(&candidates[i]);
    let Some(item) = game.state.stack.last().filter(|_| !demands.is_empty()) else {
        return Some(Verdict { complete: true, addable: Bits::of(candidates.len(), open) });
    };
    let announcement = Announcement::of(game, item, &demands);
    Some(Verdict {
        complete: announcement.with(&obliged.chosen, selected),
        addable: Bits::of(candidates.len(), |i| open(i) && announcement.extends(&obliged.chosen, &[selected, &[candidates[i]]].concat())),
    })
}

/// Whether what is demanded of the targets of `request` lets `selected` be its answer (`verdict`).
pub(crate) fn allows(game: &Game, request: &Request, selected: &[Target]) -> Result<(), &'static str> {
    let (RequestKind::ChooseTarget { obliged: Some(obliged), .. } | RequestKind::ChooseDividedTargets { obliged: Some(obliged), .. }) = &request.kind else {
        return Ok(());
    };
    let demands = demands(game, request.player);
    let Some(item) = game.state.stack.last().filter(|_| !demands.is_empty()) else { return Ok(()) };
    if Announcement::of(game, item, &demands).with(&obliged.chosen, selected) { Ok(()) } else { Err(obliged.words) }
}

/// Whether the targets of a spell `player` casts as `def` could be chosen for spliced text too, while something demands what is
/// chosen (CR 702.47d, 601.2c): the spell's own can't be judged before the cards spliced onto it are known, and are asked after.
pub(crate) fn wait_for_splice(cx: &Cx, player: PlayerId, def: &CardDef) -> bool {
    // First, as no hand need be looked through in nearly every game.
    if demands(cx, player).is_empty() {
        return false;
    }
    let splices = |&card: &ObjectId| cx.card(cx.s().obj(card).card).splice.is_some_and(|splice| splice.onto.met_by(def.types, &def.subtypes))
        && !cx.card(cx.s().obj(card).card).spell_targets().is_empty();
    cx.s().zone(Zone::hand(player)).iter().any(splices)
}

/// `options`, all that `player` may do, each spell and ability whose one target is announced with the action
/// (`targets::targets_with_action`) left with the targets that obey the most demands (CR 601.2c).
pub(crate) fn narrow_options(cx: &mut Cx, player: PlayerId, options: &mut Vec<ActionOption>) {
    let demands = demands(cx, player);
    if demands.is_empty() {
        return;
    }
    let mut kept = Vec::with_capacity(options.len());
    for mut o in std::mem::take(options) {
        if !o.target_candidates.is_empty() && announces_targets(cx, &o) {
            let card = o.source.expect("an action names its source");
            let of = |t: Target| weight(&demands, obeyed_by(&demands, t));
            let mut most = o.target_candidates.iter().map(|&t| of(t)).max().unwrap_or(0);
            if o.kind == ActionKind::CastSpell {
                let printed = cx.s().obj(card).card;
                let face = cast_face(cx.card(printed), o.index);
                if !crate::targets::targets_with_way(cx, player, printed, face, o.index) {
                    (o.targets_required, o.targets_optional) = (0, false);
                    o.target_candidates.clear();
                    kept.push(o);
                    continue;
                }
                // Offered for the targets alone that let it be cast now ("as though it had flash if it targets ..."): one that
                // lets it be cast at no such time is demanded all the same, and the cast that has it is illegal (CR 601.2e).
                if face.flash_if_targets.is_some() {
                    most = most.max(crate::cast::as_cast::targets_on_the_stack(cx, player, &o, card).into_iter().flatten().map(of).max().unwrap_or(0));
                }
            }
            o.target_candidates.retain(|&t| of(t) == most);
            if o.target_candidates.is_empty() {
                continue;
            }
        }
        kept.push(o);
    }
    *options = kept;
}

/// Whether the objects `option` names are the targets of a spell or activated ability, not what a cost takes.
fn announces_targets(cx: &Cx, option: &ActionOption) -> bool {
    match option.kind {
        ActionKind::CastSpell => true,
        ActionKind::ActivateAbility if option.index < PLAYER_SPECIAL_ACTION => {
            let ability = option.source.and_then(|source| cx.chars(source).abilities().nth(usize::from(option.index)));
            ability.and_then(|ability| activated(cx, ability)).is_some_and(|def| !def.is_mana_ability() && !def.special_action && crate::targets::targets_with_activation(def))
        }
        _ => false,
    }
}
