//! A declaration of attackers made by two players (Master Warcraft's rulings): one chooses which creatures attack, the complete group of
//! them, and then the attacking player what each of them attacks (CR 508.1a-b). The group must be one that some legal declaration has:
//! every restriction, requirement and cost holds of the declaration as it is made (CR 508.1c-d, 508.1j), whoever makes it.

use super::*;

impl AttackRules {
    /// These rules for the attacking player once `group` is chosen: every one of it attacks, and beyond that as many requirements are
    /// obeyed as any declaration of these creatures must obey (CR 508.1d). Each creature's attack is a requirement heavier than all the
    /// others together, so the solver and the judge need to know nothing else of it. `suggested` is a declaration of it.
    pub fn for_the_group(&self, group: &[ObjectId], suggested: Vec<(ObjectId, Target)>) -> AttackRules {
        let mut rules = self.forced(group);
        rules.suggested = suggested;
        rules
    }

    fn forced(&self, group: &[ObjectId]) -> AttackRules {
        let mut rules = if self.if_any.is_empty() { self.clone() } else { self.with_an_attacker() };
        rules.only_who = false;
        let weight = rules.required.len() + rules.demanded.len() + 1;
        for &attacker in group {
            rules.required.extend(std::iter::repeat_n(RequiredAttack { attacker, aim: AttackAim::Anything }, weight));
        }
        rules.most += count_u32(weight * group.len());
        rules
    }

    /// A legal declaration in which the attackers are exactly `group` (CR 508.1a-d, 508.1j), one that costs no mana where there is one;
    /// none where no such declaration is legal, or where the attacking player has refused to pay for this group and it costs something.
    pub fn declaration_of(&self, group: &[ObjectId], targets: &[Target], costs: &[AttackCost]) -> Option<Vec<(ObjectId, Target)>> {
        if group.is_empty() {
            let none = AttackRules { only_who: false, ..self.clone() };
            return none.judge(group, targets, costs, &[], false).complete.then(Vec::new);
        }
        let forced = self.forced(group);
        if self.refused.iter().any(|r| r.len() == group.len() && r.iter().all(|a| group.contains(a))) {
            return forced.solve_within(group, targets, costs, true);
        }
        forced.declaration_within(group, targets, costs)
    }

    /// Whether some group that may be chosen has all of `group` in it.
    fn group_extends(&self, group: &[ObjectId], eligible: &[ObjectId], targets: &[Target], costs: &[AttackCost]) -> bool {
        if self.forced(group).declaration_within(eligible, targets, costs).is_none() {
            return false;
        }
        // Only a group refused may be one that has a legal declaration and can't be chosen.
        self.refused.is_empty()
            || self.declaration_of(group, targets, costs).is_some()
            || eligible.iter().filter(|a| !group.contains(a)).any(|&a| self.group_extends(&[group, &[a]].concat(), eligible, targets, costs))
    }

    /// A declaration by `eligible` obeying the most these rules ask, whose costs besides mana can be paid: one that costs no mana where
    /// the solver finds one.
    fn declaration_within(&self, eligible: &[ObjectId], targets: &[Target], costs: &[AttackCost]) -> Option<Vec<(ObjectId, Target)>> {
        let found = |free_only: bool| self.solve_within(eligible, targets, costs, free_only).filter(|d| self.unpaid(d).is_none());
        if let Some(declaration) = found(true) {
            return Some(declaration);
        }
        if let Some(declaration) = found(false) {
            return Some(declaration);
        }
        if !self.costs_nonmana() || self.solve_within(eligible, targets, costs, false).is_none() {
            return None;
        }
        self.search_payable(eligible, targets)
    }

    /// The solver's declaration that obeys the most, whatever it costs besides mana (`unpaid`).
    fn solve_within(&self, eligible: &[ObjectId], targets: &[Target], costs: &[AttackCost], free_only: bool) -> Option<Vec<(ObjectId, Target)>> {
        let (obeyed, declaration) = if !self.demanded.is_empty() {
            self.solve_demands(eligible, targets, costs, &[], Some(self.most), free_only)?
        } else {
            self.solve_each(eligible, targets, costs, &self.gains(eligible, targets), &[], free_only)?
        };
        (obeyed >= self.most).then_some(declaration)
    }

    /// Every way the creatures could attack, in turn, until one obeys the most and can be paid for (CR 508.1j): only where attacks cost
    /// life or permanents and the solver, which doesn't weigh them, found one that can't be. An attack that costs what can't be spared
    /// beside those before it is given up at once, as nothing added pays for it; attacks no rule tells apart are tried once; and of creatures no
    /// rule tells apart, a later one attacks nothing that an earlier one passed over.
    fn search_payable(&self, eligible: &[ObjectId], targets: &[Target]) -> Option<Vec<(ObjectId, Target)>> {
        let gains = self.gains(eligible, targets);
        // All a rule says of one creature's attack on one target: barred or not, what it obeys, and what it costs besides mana.
        type Parts<'a> = Vec<(ObjectId, u32, &'a [ObjectId])>;
        let says = |i: usize, t: usize| {
            let (a, at) = (eligible[i], targets[t]);
            let parts: Parts = self.sacrifices.iter().filter(|s| (s.attacker, s.target) == (a, at)).map(|s| (s.source, s.count, &s.candidates[..])).collect();
            (self.bars(a, at), gains[i][t], parts, self.life_of(&[(a, at)]))
        };
        let table: Vec<Vec<_>> = (0..eligible.len()).map(|i| (0..targets.len()).map(|t| says(i, t)).collect()).collect();
        let shared = |t: usize| self.limit(targets[t]).is_some() || self.demanded.iter().any(|d| d.contains(&targets[t]));
        let alike_targets = |t: usize, u: usize| !shared(t) && !shared(u) && table.iter().all(|row| row[t] == row[u]);
        let open: Vec<usize> = (0..targets.len()).filter(|&t| !(0..t).any(|u| alike_targets(u, t))).collect();
        let groups_of = |a: ObjectId| -> Vec<(bool, bool)> { self.groups.iter().map(|g| (g.subjects.contains(&a), g.members.contains(&a))).collect() };
        // Creatures alike stand together, so that each need only look at the one before it.
        let mut order: Vec<usize> = Vec::new();
        let mut alike_last: Vec<bool> = Vec::new();
        for i in 0..eligible.len() {
            if order.contains(&i) {
                continue;
            }
            order.push(i);
            alike_last.push(false);
            for j in i + 1..eligible.len() {
                if !order.contains(&j) && table[i] == table[j] && groups_of(eligible[i]) == groups_of(eligible[j]) {
                    order.push(j);
                    alike_last.push(true);
                }
            }
        }
        // What is still to gain from each creature on.
        let mut after = vec![0u32; order.len() + 1];
        for k in (0..order.len()).rev() {
            after[k] = after[k + 1] + gains[order[k]].iter().copied().max().unwrap_or(0);
        }
        struct Search<'a> {
            rules: &'a AttackRules,
            eligible: &'a [ObjectId],
            targets: &'a [Target],
            gains: &'a [Vec<u32>],
            open: &'a [usize],
            order: &'a [usize],
            alike_last: &'a [bool],
            after: &'a [u32],
            chosen: Vec<(ObjectId, Target)>,
        }
        impl Search<'_> {
            /// Whether the creatures from the `k`th on can complete what is chosen; the one before took its `last` choice, `open.len()` for
            /// not attacking.
            fn go(&mut self, k: usize, gain: u32, last: usize) -> bool {
                if gain + self.after[k] + count_u32(self.rules.demanded.len()) < self.rules.most {
                    return false;
                }
                let has = |id| self.chosen.iter().any(|p| p.0 == id);
                if self.rules.groups.iter().any(|g| g.exceeded(has)) {
                    return false;
                }
                if k == self.order.len() {
                    return self.rules.obeyed(&self.chosen) >= self.rules.most && self.rules.groups.iter().all(|g| g.allows(has));
                }
                let i = self.order[k];
                let from = if self.alike_last[k] { last } else { 0 };
                for c in from..self.open.len() {
                    let t = self.open[c];
                    let attack = (self.eligible[i], self.targets[t]);
                    if self.rules.bars(attack.0, attack.1) || !self.rules.room(attack.1, &self.chosen) {
                        continue;
                    }
                    self.chosen.push(attack);
                    if self.rules.unpaid(&self.chosen).is_none() && self.go(k + 1, gain + self.gains[i][t], c) {
                        return true;
                    }
                    self.chosen.pop();
                }
                self.go(k + 1, gain, self.open.len())
            }
        }
        let mut search = Search { rules: self, eligible, targets, gains: &gains, open: &open, order: &order, alike_last: &alike_last, after: &after, chosen: Vec::new() };
        search.go(0, 0, 0).then_some(search.chosen)
    }

    /// `judge_in` of the choice of which creatures attack alone (`only_who`): what each of `attacks` names to attack is no part of the answer.
    /// It is complete where some legal declaration has exactly these attackers, and a creature may be added, at anything it may attack,
    /// where some legal declaration has it beside them. What it costs is the attacking player's to choose, unless there is one thing to attack.
    pub(super) fn judge_who(
        &self,
        eligible: &[ObjectId],
        targets: &[Target],
        costs: &[AttackCost],
        attacks: &[(ObjectId, Target)],
        addable: bool,
        read: SacrificeWords,
    ) -> AttackVerdict {
        let group: Vec<ObjectId> = attacks.iter().map(|x| x.0).collect();
        let issue = |creature, words: &str, rule| Some(AttackIssue { creature, words: words.to_string(), other: None, rule });
        let twice = (0..group.len()).find(|&i| group[..i].contains(&group[i]));
        let wrong = match (twice, group.iter().find(|a| !eligible.contains(a))) {
            (Some(i), _) => issue(group[i], "can attack only once", "508.1a"),
            (None, Some(&a)) => issue(a, "can't attack", "508.1c"),
            (None, None) => None,
        };
        if wrong.is_some() {
            return AttackVerdict { issue: wrong, ..AttackVerdict::default() };
        }
        let extended = |creature: ObjectId| self.group_extends(&[&group[..], &[creature]].concat(), eligible, targets, costs);
        let declaration = self.declaration_of(&group, targets, costs);
        let others = || eligible.iter().copied().filter(|a| !group.contains(a));
        let more: Vec<ObjectId> = if addable { others().filter(|&a| extended(a)).collect() } else { Vec::new() };
        let found = if declaration.is_some() {
            None
        } else {
            // One that must attack and may beside these, or else these are too many, too few or can't be paid for together.
            let asked = |a: ObjectId| self.required.iter().chain(self.if_any.iter().filter(|_| !group.is_empty())).any(|r| r.attacker == a);
            let must = others().filter(|&a| asked(a)).find(|&a| extended(a));
            match must {
                Some(creature) => issue(creature, "must attack", "508.1d"),
                None if group.is_empty() => AttackRules { only_who: false, ..self.clone() }.judge_in(eligible, targets, costs, &[], false, read).issue,
                None if !self.refused.is_empty() && (AttackRules { refused: Vec::new(), ..self.clone() }).declaration_of(&group, targets, costs).is_some() => {
                    issue(group[0], "can't attack with this group again: the cost was not paid", "508.1d")
                }
                None => issue(group[0], "can't attack with this group", "508.1c"),
            }
        };
        let only = declaration.filter(|_| targets.len() == 1).unwrap_or_default();
        AttackVerdict {
            complete: found.is_none(),
            addable: more.iter().flat_map(|&a| targets.iter().map(move |&t| (a, t))).filter(|&(a, t)| !self.bars(a, t)).collect(),
            issue: found,
            cost: AttackCost::total(costs, &only),
            nonmana: self.nonmana_words_in(&only, read),
            free: false,
        }
    }
}
