//! Paying the mana of a cost (CR 601.2g-h, 106.6): what each unit in the pool may pay and for what purpose, choosing between the
//! ways, and spending it, with the parts whose objects pay for mana besides (`PayRule::for_mana`: convoke, delve).

use cantrip_api::*;
use cantrip_state::{ManaPart, ManaTaken};

use crate::{Cx, ops, R, static_rules, Stop};
use crate::cast::announce::{
    announce_twobrids_for, SymbolLifePaid, x_mana_as_paid,
};
use crate::cast::as_cast::{AsFace, face_of};
use crate::static_rules::{AnyColorFrom, AS_ITSELF, AsThough, SNOW};
use crate::mana::search::{Demand, Supply, transport_flow, transport_flow_as, transports};
use crate::mana::spending::{GENERIC, ManaGroup, pays, pays_only_as, pays_owed, Spending, stands_for, Symbol};
use crate::pay::bans;
use crate::pay::executor::PaymentScope;
use crate::pay::bans::life_paid;
use crate::pay::offer::rest_payable;
use crate::permissions::{exile_casts_of, spell_has_way};

// --- Paying ----------------------------------------------------------------------------------------------------------

/// One way the mana spent so far may have paid its cost (CR 601.2h), what it leaves: which symbol each unit paid is no choice the payer is
/// asked and no part of what was spent, so the units are judged together, never one bound to a symbol that another way leaves for the
/// rest. `pay_mana_used` keeps every way that may matter (`unit_pays`), and offers what pays something in any of them.
#[derive(Clone, Copy)]
struct Way {
    /// What is still owed.
    owed: ManaCost,
    /// What is left of the mana cost's share a rule reaches (`Helpers::mana_cost`).
    on: ManaCost,
    /// The mana of each type spent on X's part, where only some mana may pay it (CR 107.3, 601.2h: `Event::SpentOnX`).
    on_x: [u32; 6],
}

impl Way {
    /// What mana and creatures tapped for convoke still have to pay, `generic_paid` of the generic mana paid otherwise (delve, improvise,
    /// waterbend).
    fn left(&self, generic_paid: u32) -> ManaCost {
        ManaCost { generic: self.owed.generic.saturating_sub(generic_paid), ..self.owed }
    }

    /// Whether what has paid instead of mana can still have paid something each in this way (CR 601.2h, 702.51a).
    fn holds(&self, generic_paid: u32, convoking: &[ColorSet]) -> bool {
        generic_paid <= self.owed.generic && (convoking.is_empty() || can_convoke(&self.left(generic_paid), convoking))
    }
}

/// One unit of mana as the payer spends it.
struct Unit {
    mana: Mana,
    /// What it is spent as (`ActionOption::spend_as`), its own type otherwise: which symbol it is taken to have paid first.
    lead: Mana,
    snow: bool,
    /// Whether it is spent on {S}.
    pay_snow: bool,
    /// Whether it can't pay generic costs (CR 106.6, `ManaGroup::judged`).
    apart: bool,
}

impl Unit {
    /// Ordinary mana, spent as itself.
    fn plain(mana: Mana) -> Unit {
        Unit { mana, lead: mana, snow: false, pay_snow: false, apart: false }
    }
}

/// What `unit`, spent as `how` lets mana be spent, may leave of `owed`, and of `on`, the mana cost's share of it that `on_any` lets other
/// mana pay (CR 609.4b), which loses what it pays of it: one for each kind of symbol it may pay (`mana::spending`), the likeliest first -
/// a symbol of the type it is spent as, a hybrid one with a half of it, another it may pay, X's part, the generic mana last; and one the
/// share does not cover before one it does, since other mana could pay that later. A way that leaves what fewer things could pay than
/// another way does is left out: generic mana paid by what could pay a symbol, unless some of the payer's mana can't pay generic costs
/// (CR 106.6), and a hybrid symbol paid by what could pay its own type's alone. So a cost with no hybrid symbol, paid with ordinary mana,
/// has one way.
fn unit_pays(how: &Spending, on_any: AnyMana, on: &ManaCost, owed: &ManaCost, unit: &Unit) -> Vec<(ManaCost, ManaCost)> {
    let mut out: Vec<(ManaCost, ManaCost)> = Vec::new();
    let types = how.types(1 << unit.mana as u8, unit.snow);
    let shared = if on_any != AnyMana::No && any_type_part(on) { stands_for(on_any) } else { 0 };
    let x_part = owed.x_part();
    let snow = (unit.snow && !unit.apart && owed.snow > 0).then(|| (ManaCost { snow: owed.snow - 1, ..*owed }, *on));
    if unit.pay_snow {
        out.extend(snow);
    }
    let lead = 1u8 << unit.lead as u8;
    let bits = |(a, b): (Mana, Mana)| 1u8 << a as u8 | 1 << b as u8;
    for share in [false, true] {
        if share && shared == 0 {
            break;
        }
        let pays = if share { types | shared } else { types };
        // How many of a kind of symbol are the share's (none of {C} where mana as though of any color reaches it), or are not.
        let of = |all: u32, part: u32, reached: bool| {
            let part = if reached { part.min(all) } else { 0 };
            if share { part } else { all - part }
        };
        for first in [true, false] {
            for i in (0..6).filter(|&i| (lead & 1 << i != 0) == first && pays & 1 << i != 0) {
                if of(owed.symbols[i], on.symbols[i], shared & 1 << i != 0) > 0 {
                    let (mut left, mut left_on) = (*owed, *on);
                    left.symbols[i] -= 1;
                    if share { left_on.symbols[i] -= 1; }
                    out.push((left, left_on));
                    // Its own symbol, which nothing else it could pay asks for less than.
                    if first && types == lead && shared == 0 && !how.tells_apart() {
                        if !unit.pay_snow { out.extend(snow); }
                        return out;
                    }
                }
            }
            for (pair, n) in owed.hybrid.kinds().filter(|&(pair, _)| (lead & bits(pair) != 0) == first && pays & bits(pair) != 0) {
                if of(n, on.hybrid.count(pair), shared != 0) > 0 {
                    let (mut left, mut left_on) = (*owed, *on);
                    left.hybrid.remove(pair);
                    if share { left_on.hybrid.remove(pair); }
                    out.push((left, left_on));
                }
            }
        }
    }
    if !unit.apart {
        // X's part by a type that may pay it, or as though the unit were one (CR 609.4b): where it takes one of each, each of them.
        let may = owed.x_mana.types & if on.x > 0 { types | shared } else { types };
        if x_part > 0 {
            let mut taken = Mana::ALL.into_iter().filter(|&m| may & 1 << m as u8 != 0).collect::<Vec<_>>();
            taken.sort_by_key(|&m| m != unit.lead);
            for m in taken.into_iter().take(if owed.x_mana.one_each { 6 } else { 1 }) {
                let mut left = *owed;
                left.spend_generic(m);
                out.push((left, *on));
            }
        }
    }
    // A symbol a view shows as generic mana (`ManaCost::as_generic`), then the generic mana any mana pays.
    let any_symbols = owed.any_symbols().min(owed.plain_generic());
    if any_symbols > 0 {
        let mut left = *owed;
        left.spend_plain(1);
        left.as_generic = AsGeneric::of(any_symbols - 1);
        out.push((left, *on));
    }
    if !unit.apart && owed.plain_generic() > any_symbols && (out.is_empty() || how.tells_apart()) {
        let mut left = *owed;
        left.spend_plain(1);
        out.push((left, *on));
    }
    if !unit.pay_snow {
        out.extend(snow);
    }
    out
}

/// `ways` once one more unit is spent (`unit_pays`), each once, those left out in which what has paid instead of mana could no longer
/// have (`Way::holds`). A unit that pays X's part is counted in `on_x` by its own type, whatever it was spent as though it were (CR
/// 609.4b). X's part is what is left of it once what has paid generic mana instead of mana (`generic_paid`) and the creatures tapped for
/// convoke have paid theirs (`convoking`), which take X's part first.
fn spend_unit(ways: &mut Vec<Way>, how: &Spending, on_any: AnyMana, unit: &Unit, generic_paid: u32, convoking: &[ColorSet]) {
    let x_left = |way: &Way| if way.owed.x_mana.is_any() { 0 } else { convoked(&way.left(generic_paid), convoking).x_part() };
    let mut next: Vec<Way> = Vec::with_capacity(ways.len());
    let mut seen = std::collections::HashSet::new();
    for way in ways.iter() {
        let pays = unit_pays(how, on_any, &way.on, &way.owed, unit);
        let one = ways.len() == 1 && pays.len() == 1;
        let before = x_left(way);
        for (owed, on) in pays {
            if !one && !seen.insert((owed, on)) {
                continue;
            }
            let mut left = Way { owed, on, on_x: way.on_x };
            if !left.holds(generic_paid, convoking) {
                continue;
            }
            if x_left(&left) < before {
                left.on_x[unit.mana as usize] += 1;
            }
            next.push(left);
        }
    }
    *ways = next;
}

/// The mana of each type that pays X's part of `due` (CR 107.3, 601.2h) where the pool pays it one way: the one shape X's
/// part could be paid in (`ManaCost::x_shapes`) that `pays`, nothing where `due` has no such part. `None` where more than
/// one shape could be paid: which mana pays X is then the payer's choice, made as they spend the mana unit by unit.
fn x_paid_one_way(due: &ManaCost, pays: impl Fn(&ManaCost) -> bool) -> Option<[u32; 6]> {
    if due.x_part() == 0 {
        return Some([0; 6]);
    }
    let mut one = None;
    for shape in due.x_shapes() {
        if !pays(&shape) {
            continue;
        }
        if one.is_some() {
            return None;
        }
        one = Some(std::array::from_fn(|m| shape.symbols[m] - due.symbols[m]));
    }
    one
}

/// Whether `player` has an effect giving them a rule for paying one spell's mana cost
/// (`EffectKind::ManaCostRuleForOneSpell`, CR 609.4b, 611.2a): only then does a cast keep the mana cost's share of its total
/// apart as it is paid. Looked for only where a spell is cast or its castability judged.
pub(crate) fn has_mana_cost_spend_rules(s: &cantrip_state::GameState, player: PlayerId) -> bool {
    !s.effects.is_empty() && s.effects.iter().any(|e| matches!(e.kind, EffectKind::ManaCostRuleForOneSpell { .. }) && e.controller == player)
}

/// What each of `player`'s rules for paying one spell's mana cost lets be spent on the mana cost of `spell` (CR 609.4b): the
/// position of its effect, and what it lets (`AnyMana`). The rule is asked as the effect's source and controller (`Asker`),
/// of the spell `q` reads - on the stack as it is cast, or the card as the spell it would be as its castability is judged
/// (`AsFace`).
fn mana_cost_spend_answers(q: &dyn Query, cx: &Cx, player: PlayerId, spell: ObjectId) -> Vec<(usize, AnyMana)> {
    let spending = SpendingAsked { player, source: Some(spell), purpose: SpendingFor::Casting };
    cx.s()
        .effects
        .iter()
        .enumerate()
        .filter_map(|(at, e)| match e.kind {
            EffectKind::ManaCostRuleForOneSpell { card, index } if e.controller == player => {
                let asker = crate::static_rules::lasting_asker(q, e, RuleList::ManaCostSpendRules, card, usize::from(index));
                let lets = cx.card(card).mana_cost_spend_rules.get(usize::from(index)).map_or(AnyMana::No, |rule| (rule.lets)(q, &asker, &spending));
                (lets != AnyMana::No).then_some((at, lets))
            }
            _ => None,
        })
        .collect()
}

/// The widest of `mana_cost_spend_answers`.
pub(crate) fn mana_cost_spending(q: &dyn Query, cx: &Cx, player: PlayerId, spell: ObjectId) -> AnyMana {
    if !has_mana_cost_spend_rules(cx.s(), player) {
        return AnyMana::No;
    }
    mana_cost_spend_answers(q, cx, player, spell).into_iter().map(|(_, lets)| lets).max().unwrap_or(AnyMana::No)
}

/// Whether `on`, the mana cost's share of a total that such a rule lets other mana pay, has anything it may change: a symbol
/// a type of mana is asked for by - a Phyrexian one too, which is one mana of its color once it is announced as paid with
/// mana rather than 2 life (CR 107.4f, 601.2b; `on_announced` follows it) - or an {X} whose mana may be restricted.
pub(crate) fn any_type_part(on: &ManaCost) -> bool {
    on.symbols != [0; 6] || !on.hybrid.is_empty() || on.twobrid != [0; 5] || on.has_phyrexian() || on.x > 0
}

/// A face's mana cost `cost` as the share of a total such a rule reaches is judged by the advice (CR 609.4b): a Phyrexian
/// symbol is its color's once it is announced as mana (CR 107.4f, 601.2b), as the advice reads it (`phyrexian_with_life`);
/// every other symbol as it is. With what `player`'s rules let be spent on it, cast as `face` of `card`; none where no rule
/// does.
pub(crate) fn mana_cost_share_judged(cx: &Cx, player: PlayerId, card: ObjectId, face: &CardDef, cost: &ManaCost) -> (AnyMana, ManaCost) {
    if !has_mana_cost_spend_rules(cx.s(), player) {
        return (AnyMana::No, ManaCost::ZERO);
    }
    let lets = match face_of(cx, card, face) {
        Some(f) => mana_cost_spending(&AsFace { cx, spell: card, face: f }, cx, player, card),
        None => mana_cost_spending(cx, cx, player, card),
    };
    if lets == AnyMana::No {
        return (AnyMana::No, ManaCost::ZERO);
    }
    let mut on = *cost;
    for (i, n) in std::mem::take(&mut on.phyrexian).into_iter().enumerate() {
        on.symbols[Color::ALL[i].mana() as usize] += n;
    }
    // A hybrid Phyrexian symbol announced as mana is its two-color hybrid symbol.
    on.hybrid_phyrexian_as_mana();
    (lets, on)
}

/// The mana a payer is asked for: `owed` with every symbol `any` lets any mana pay, and every symbol of `on` (the spell's
/// mana cost's share) it still has that `on_any` lets other mana pay, paid as generic (CR 609.4b). The cost is not changed:
/// this is the payment's view of it.
pub(crate) fn as_paid_on(any: AnyMana, on_any: AnyMana, on: &ManaCost, owed: &ManaCost) -> ManaCost {
    if on_any != AnyMana::No && any_type_part(on) { any.view(&owed.paid_with_any_on(on, on_any == AnyMana::Type)) } else { any.view(owed) }
}

/// Whether the mana a spell's payment spent (`paid`, of which `snow` came from snow sources), with the creatures that
/// convoked it (`convoking`, by their colors, CR 702.51a) and the generic mana paid other than with mana (`generic_paid`:
/// delve, improvise, waterbend), could have paid `total` with mana spent as though it were of another kind only as `any`
/// lets it on the whole total and `on_any` on the mana cost's share `on` (CR 609.4b). Which symbol each unit paid is no part
/// of the payment - "it doesn't change what mana was actually spent" - so a rule for one spell is used only by a spell that
/// needed it (`use_up_mana_cost_spend_rule`). A flow from the mana and the creatures to the symbols (`transports`): a creature
/// pays a symbol of one of its colors or generic mana (X's part too: what restricts X restricts mana, CR 107.3), mana a
/// symbol of its type, X's part where it may, or generic. `wider`: mana spent while a wider reading than `any` held (a
/// permission that left between units, CR 611.3a), or while it could be spent as though it were another type (Sunglasses of
/// Urza's), each unit of which stands for the types that reading let it, by its own type (any color, any type, red for white)
/// as well as its own - as it could when it was spent.
#[allow(clippy::too_many_arguments)]
fn paid_with(any: AnyMana, on_any: AnyMana, on: &ManaCost, total: &ManaCost, paid: &ManaPool, snow: &[u32; 6], wider: &[SpentAs], convoking: &[ColorSet], generic_paid: u32) -> bool {
    /// The mark on a creature's supply: it pays generic mana and X's part whatever restricts X's mana.
    const CREATURE: u8 = 1 << 6;
    let mut cost = as_paid_on(any, on_any, on, total);
    // What paid generic mana other than with mana takes X's part first, as the payment takes it (`ManaCost::x_part`).
    cost.generic -= generic_paid.min(cost.generic);
    let mut supply: Vec<Supply> = Vec::new();
    for SpentAs { stood, paid, snow, apart } in std::iter::once(SpentAs { stood: AS_ITSELF, paid: *paid, snow: *snow, apart: false }).chain(wider.iter().copied()) {
        // Mana that can't pay generic costs (CR 106.6) paid only symbols.
        let restriction = apart.then_some(ManaRestriction::NotGeneric);
        for m in 0..6 {
            let plain = paid.0[m] - snow[m].min(paid.0[m]);
            supply.push(Supply { snow: false, stage: 0, types: 1 << m | stood[m], restriction, n: plain });
            supply.push(Supply { snow: true, stage: 0, types: 1 << m | stood[m] | stood[SNOW], restriction, n: snow[m].min(paid.0[m]) });
        }
    }
    for &colors in convoking {
        let types = Color::ALL.iter().filter(|&&c| colors.has(c)).fold(CREATURE, |t, &c| t | 1 << c.mana() as u8);
        supply.push(Supply { snow: false, stage: 0, types, restriction: None, n: 1 });
    }
    supply.retain(|s| s.n > 0);
    let demand = |n: u32, types: u8, snow: bool| Demand { snow, stage: 1, types, how: Spending::PLAIN, n };
    let mut base: Vec<Demand> = (0..6).map(|m| demand(cost.symbols[m], 1 << m, false)).collect();
    base.extend(cost.hybrid.kinds().map(|((a, b), n)| demand(n, (1 << a as usize) | (1 << b as usize), false)));
    let any_symbols = cost.any_symbols().min(cost.plain_generic());
    base.push(demand(cost.plain_generic() - any_symbols, Symbol::Generic.types() | CREATURE, false));
    base.push(demand(any_symbols, Symbol::Any.types() | CREATURE, false));
    base.push(demand(cost.snow, Symbol::Snow.types(), true));
    let part = cost.x_part();
    if part == 0 {
        base.retain(|d| d.n > 0);
        return transports(&supply, &base);
    }
    if !cost.x_mana.one_each {
        base.push(demand(part, Symbol::X(cost.x_mana).types() | CREATURE, false));
        base.retain(|d| d.n > 0);
        return transports(&supply, &base);
    }
    // One of each type at most (Emblazoned Golem): creatures pay some of it, and mana each set of as many types as is left.
    let types: Vec<u8> = (0..6u8).filter(|&m| cost.x_mana.types & (1 << m) != 0).collect();
    let creatures = count_u32(convoking.len());
    (0..=part.min(creatures)).any(|by_creatures| {
        let by_mana = part - by_creatures;
        (0u32..1 << types.len()).filter(|set| set.count_ones() == by_mana).any(|set| {
            let mut demands = base.clone();
            demands.push(demand(by_creatures, CREATURE, false));
            demands.extend(types.iter().enumerate().filter(|(i, _)| set & (1 << i) != 0).map(|(_, &m)| demand(1, 1 << m | GENERIC, false)));
            demands.retain(|d| d.n > 0);
            transports(&supply, &demands)
        })
    })
}

/// Mana spent under one reading of what it could be spent as (`paid_with`): by type, how much of it from snow sources, the types each
/// type of it, and what of it came from a snow source, stood for besides its own, and whether it can't pay generic costs (`ManaRestriction::pays_generic`).
#[derive(Clone, Copy)]
struct SpentAs {
    stood: AsThough,
    paid: ManaPool,
    snow: [u32; 6],
    apart: bool,
}

/// Uses up the rule for paying one spell's mana cost (`EffectKind::ManaCostRuleForOneSpell`, CR 611.2a: "for one spell this
/// turn") that the payment of `spell` just made needed: none where the mana it spent could have paid `total` without one
/// (`paid_with`); otherwise the one letting the least that could have. One spell uses one: two such effects are two spells.
/// `spent_under`: the mana spent while each reading of what other rules let be spent held (by `AnyMana`, with its snow);
/// `any`, the last, for a payment that spent none. `spent_as_though`: the mana spent while some type could be spent as though
/// it were another (`credit_reading`), with what each type of it stood for. Each unit could pay what it could as it was spent.
#[allow(clippy::too_many_arguments)]
fn use_up_mana_cost_spend_rule(cx: &mut Cx, player: PlayerId, spell: ObjectId, any: AnyMana, spent_under: &[(ManaPool, [u32; 6]); 3], spent_as_though: &[(AnyMana, SpentAs)], on: &ManaCost, total: &ManaCost, convoking: &[ColorSet], generic_paid: u32) {
    let judged: &Cx = cx;
    let mut answers = mana_cost_spend_answers(judged, judged, player, spell);
    // The narrowest reading any mana was spent under is the cost's view; what was spent under a wider one stands for more.
    let readings = [AnyMana::No, AnyMana::Color, AnyMana::Type];
    let base = readings
        .into_iter()
        .find(|&a| spent_under[a as usize].0 != ManaPool::default() || spent_as_though.iter().any(|&(under, ..)| under == a))
        .unwrap_or(any);
    let mut wider: Vec<SpentAs> = readings
        .into_iter()
        .filter(|&a| a > base && spent_under[a as usize].0 != ManaPool::default())
        .map(|a| SpentAs { stood: [stands_for(a); 7], paid: spent_under[a as usize].0, snow: spent_under[a as usize].1, apart: false })
        .collect();
    wider.extend(spent_as_though.iter().map(|&(_, spent)| spent));
    let (paid, snow) = &spent_under[base as usize];
    let pays = |lets: AnyMana| paid_with(base, lets, on, total, paid, snow, &wider, convoking, generic_paid);
    if pays(AnyMana::No) {
        return;
    }
    answers.sort_by_key(|a| a.1);
    let Some(&(at, _)) = answers.iter().find(|a| pays(a.1)) else { return };
    let keep: Vec<bool> = (0..cx.s().effects.len()).map(|i| i != at).collect();
    cx.st().effects_keep(&keep);
    // An effect that ends changes the game with no event (CR 603.8).
    cx.state_changed();
}

/// How the pool would pay `owed`: none (it cannot), exactly one way, or more than one.
pub(crate) enum Ways {
    None,
    One([u32; 6]),
    Many,
}

/// What of `owed` the pool does not cover, for the payer to make mana for: each colored symbol the pool has the color for
/// is covered, a hybrid or Phyrexian symbol by either of its colors, and the generic mana by what is left over. Advice for
/// the prompt, not a payment: the pool is spent once it covers the whole cost. Hybrid symbols of several kinds that this leaves uncovered are
/// matched to the pool with the rest, for which half pays each decides how much it covers.
pub(super) fn uncovered(pool: &ManaPool, owed: &ManaCost) -> ManaCost {
    let left = uncovered_in_order(pool, owed);
    if left.hybrid.is_empty() || owed.hybrid.kinds().count() < 2 || owed.has_phyrexian() || owed.twobrid != [0; 5] {
        return left;
    }
    let most = quality_uncovered(&pool_groups(pool), owed, &Spending::PLAIN);
    if most.mana_value() < left.mana_value() { most } else { left }
}

/// `uncovered`, each symbol covered in its order.
fn uncovered_in_order(pool: &ManaPool, owed: &ManaCost) -> ManaCost {
    let mut left = pool.0;
    let mut out = *owed;
    for mana in Mana::ALL {
        let i = mana as usize;
        let take = left[i].min(out.symbols[i]);
        left[i] -= take;
        out.symbols[i] -= take;
    }
    // A hybrid symbol by its first half while the pool has that, then by its second.
    out.hybrid = Hybrids::NONE;
    for ((a, b), n) in owed.hybrid.kinds() {
        let by_a = n.min(left[a as usize]);
        left[a as usize] -= by_a;
        let by_b = (n - by_a).min(left[b as usize]);
        left[b as usize] -= by_b;
        out.hybrid.add((a, b), n - by_a - by_b);
    }
    for (i, n) in out.phyrexian.iter_mut().enumerate() {
        let take = left[i].min(*n);
        left[i] -= take;
        *n -= take;
    }
    // A hybrid Phyrexian symbol by either of its colors.
    if out.hybrid_phyrexian != [0; 10] {
        for (i, n) in out.hybrid_phyrexian.iter_mut().enumerate() {
            let (a, b) = ManaCost::hybrid_phyrexian_pair(i);
            for m in [a, b] {
                let take = (*n).min(u8::try_from(left[m as usize]).unwrap_or(u8::MAX));
                left[m as usize] -= u32::from(take);
                *n -= take;
            }
        }
    }
    // X's part, by the mana that may pay it (CR 107.3, 601.2h); then the rest of the generic mana by what is left over.
    for mana in Mana::ALL {
        while out.x_part() > 0 && out.x_mana.may_pay(mana) && left[mana as usize] > 0 {
            left[mana as usize] -= 1;
            out.spend_generic(mana);
        }
    }
    let spare: u32 = left.iter().sum();
    out.spend_plain(spare);
    out
}

pub(crate) fn ways(pool: &ManaPool, owed: &ManaCost) -> Ways {
    if owed.snow > 0 { return Ways::None; }
    // X's part that only some mana may pay ("Spend only black mana on X", CR 107.3, 601.2h): each shape it could be paid in
    // (`ManaCost::x_shapes`) is a way, and shapes that spend the same mana are the same way.
    if owed.x_part() > 0 {
        let mut one: Option<[u32; 6]> = None;
        for shape in owed.x_shapes() {
            match ways(pool, &shape) {
                Ways::None => {}
                Ways::Many => return Ways::Many,
                Ways::One(spent) if one.is_some_and(|o| o != spent) => return Ways::Many,
                Ways::One(spent) => one = Some(spent),
            }
        }
        return one.map_or(Ways::None, Ways::One);
    }
    // How a Phyrexian or a monocolored hybrid symbol is paid is announced before the pool pays it (`announce_life`,
    // `announce_twobrids`, `pool_pays`). One not announced is never free: mana pays a Phyrexian symbol only with its color
    // (CR 107.4f), and a {2/C} symbol is paid with its color or {2} (CR 107.4e), a choice of the payer's.
    let mut owed = *owed;
    for (color, n) in std::mem::take(&mut owed.phyrexian).into_iter().enumerate() {
        let mana = &mut owed.symbols[Color::ALL[color].mana() as usize];
        *mana += n;
    }
    // A hybrid Phyrexian symbol only with either of its colors (CR 107.4f), as its hybrid symbol.
    owed.hybrid_phyrexian_as_mana();
    if owed.twobrid != [0; 5] {
        return if pool_pays(pool, &owed, 0, AnyMana::No) { Ways::Many } else { Ways::None };
    }
    let owed = &owed;
    let mut left = pool.0;
    let mut spent = [0u32; 6];
    for mana in Mana::ALL {
        let need = owed.symbols[mana as usize];
        if left[mana as usize] < need {
            return Ways::None;
        }
        left[mana as usize] -= need;
        spent[mana as usize] += need;
    }
    // A hybrid symbol is paid one way when only one of its colors is in the pool, and is a choice when both are.
    for ((a, b), n) in owed.hybrid.kinds() {
        let only = match (left[a as usize] > 0, left[b as usize] > 0) {
            (true, false) => a,
            (false, true) => b,
            // The payer's choice, where the pool can pay them all.
            (true, true) => return if quality_plan(&pool_groups(pool), owed, &Spending::PLAIN).is_some() { Ways::Many } else { Ways::None },
            (false, false) => return Ways::None,
        };
        // Symbols of the kind one by one: once that color runs out, the next has neither.
        if left[only as usize] < n {
            return Ways::None;
        }
        left[only as usize] -= n;
        spent[only as usize] += n;
    }
    let generic = owed.generic;
    let spare: u32 = left.iter().sum();
    if spare < generic {
        return Ways::None;
    }
    let kinds = left.iter().filter(|&&n| n > 0).count();
    if generic == 0 || spare == generic || kinds == 1 {
        let mut g = generic;
        for mana in Mana::ALL {
            let take = left[mana as usize].min(g);
            spent[mana as usize] += take;
            g -= take;
        }
        return Ways::One(spent);
    }
    Ways::Many
}

/// The groups of a pool of ordinary mana `pool`.
fn pool_groups(pool: &ManaPool) -> Vec<ManaGroup> {
    Mana::ALL.into_iter().filter(|&m| pool.get(m) > 0).map(|m| ManaGroup { mana: m, snow: false, restriction: None, from: None, n: pool.get(m) }).collect()
}

/// The mana in `player`'s pool `how` may spend (its restriction lets it pay for what is paid for, CR 106.6, and its source was one whose
/// mana may be, CR 106.3), as groups: by type,
/// snow source (CR 107.4h), restriction, and the source a rule tells it apart by among `told` (CR 106.3).
pub(super) fn quality_groups(cx: &Cx, player: PlayerId, how: &Spending, told: &[ManaPart]) -> Vec<ManaGroup> {
    let mut groups: Vec<ManaGroup> = Vec::new();
    for row in cx.s().mana_from_of(player).filter(|e| how.admits(e.restriction) && how.admits_source(e.kinds)) {
        let from = told.iter().find(|p| p.holds(row)).copied();
        for mana in Mana::ALL {
            let n = row.pool.get(mana);
            if n == 0 { continue; }
            match groups.iter_mut().find(|g| g.mana == mana && g.snow == row.snow() && g.restriction == row.restriction && g.from == from) {
                Some(group) => group.n += n,
                None => groups.push(ManaGroup { mana, snow: row.snow(), restriction: row.restriction, from, n }),
            }
        }
    }
    groups
}

/// The groups as the flow supplies them, their restrictions already judged (`quality_groups`): what each unit pays is the
/// relation's, as the demands spend it (`Demand::how`), mana that can't pay generic costs still said to be (`ManaGroup::judged`).
fn group_supply(groups: &[ManaGroup]) -> Vec<Supply> {
    groups.iter().map(|g| Supply { stage: 0, types: 1 << g.mana as u8, restriction: g.judged(), n: g.n, snow: g.snow }).collect()
}

/// A full allocation of `groups` to `owed`, as `how` spends them, and whether it is unique. Residual alternative paths identify
/// choices without enumerating mana units, so even a large {S} cost paid one way is one operation (CR 601.2h).
pub(super) fn quality_plan(groups: &[ManaGroup], owed: &ManaCost, how: &Spending) -> Option<(Vec<u32>, bool)> {
    let supply = group_supply(groups);
    let mut found: Option<(Vec<u32>, bool)> = None;
    // X's part that only some mana may pay (CR 107.3, 601.2h) in each way it could be paid.
    for mut demand in Demand::shapes(owed, 1, how) {
        demand.retain(|d| d.n > 0);
        let Some(flow) = transport_flow(&supply, &demand) else { continue };
        if let Some((used, _)) = found { return Some((used, false)); }
        let first = 1 + supply.len();
        let used = (0..supply.len()).map(|i| (0..demand.len()).map(|j| flow[first + j][1 + i]).sum::<u64>() as u32).collect();
        found = Some((used, allocated_one_way(&flow, supply.len(), demand.len())));
    }
    found
}

/// Whether the full allocation `flow` leaves of `supplies` to `demands` is the only one: no other path from a supply to a demand it pays.
fn allocated_one_way(flow: &[Vec<u64>], supplies: usize, demands: usize) -> bool {
    for (i, j) in (0..supplies).flat_map(|i| (0..demands).map(move |j| (i, j))) {
        let (start, end) = (1 + i, 1 + supplies + j);
        if flow[end][start] == 0 { continue; }
        let mut seen = vec![false; flow.len()];
        let mut queue = std::collections::VecDeque::from([start]);
        seen[start] = true;
        while let Some(here) = queue.pop_front() {
            for next in 0..flow.len() {
                if (here, next) == (start, end) || seen[next] || flow[here][next] == 0 { continue; }
                if next == end { return false; }
                seen[next] = true;
                queue.push_back(next);
            }
        }
    }
    true
}

/// What a maximum valid allocation of `groups` to `owed`, as `how` spends them, leaves unpaid, without counting one snow unit
/// twice; X's part that only some mana may pay (CR 107.3, 601.2h) in the way that leaves the least.
pub(super) fn quality_uncovered(groups: &[ManaGroup], owed: &ManaCost, how: &Spending) -> ManaCost {
    let supply = group_supply(groups);
    let part = owed.x_part();
    let left_of = |demand: &[Demand]| {
        let Some(residual) = transport_flow_as(&supply, demand, true) else { return *owed };
        let (first, sink) = (1 + supply.len(), residual.len() - 1);
        let mut left = (first..sink).map(|d| residual[d][sink] as u32);
        // The demands in their order (`Demand::of`, `Demand::shapes`): each type, each kind of hybrid symbol, the generic and the snow
        // mana, the symbols any mana pays where there are some, then X's part.
        let mut next = || left.next().unwrap_or(0);
        let mut out = *owed;
        for symbol in &mut out.symbols { *symbol = next(); }
        out.hybrid = Hybrids::NONE;
        for (pair, _) in owed.hybrid.kinds() { out.hybrid.add(pair, next()); }
        out.generic = next();
        out.snow = next();
        let any_symbols = if owed.any_symbols() > 0 { next() } else { 0 };
        out.as_generic = AsGeneric::of(any_symbols);
        out.generic += any_symbols;
        if part > 0 {
            out.not_x = out.generic;
            // Asked for more of one each than there are types, it can't be paid: all of it is left.
            let asked = demand.len() - Demand::fixed(owed);
            out.generic += if asked == 0 { part } else { (0..asked).map(|_| next()).sum::<u32>() };
        }
        out
    };
    let mut shapes = Demand::shapes(owed, 1, how);
    if shapes.is_empty() {
        shapes = Demand::shapes(&owed.without_x_part(), 1, how);
    }
    shapes.iter().map(|demand| left_of(demand)).min_by_key(ManaCost::mana_value).unwrap_or(*owed)
}

/// Names in an `AssignMana` option the part its mana is of (`ManaPart`), none for mana no rule tells apart.
fn name_part(option: &mut ActionOption, part: Option<ManaPart>) {
    let Some(part) = part else { return };
    (option.source, option.rider, option.kinds) = (part.source, part.rider, part.kinds);
}

/// The part of `told` an `AssignMana` option or answer names (`name_part`).
fn named_part(told: &[ManaPart], source: Option<ObjectId>, rider: u32, kinds: SourceKinds) -> Option<ManaPart> {
    told.iter().find(|p| (p.source, p.rider, p.kinds) == (source, rider, kinds)).copied()
}

/// The pool's `groups` that would pay something of `owed`, as `how` spends them (`pays`), as `AssignMana` options: each as itself on
/// a symbol other than {S}, on {S} (CR 107.4h), and as though it were another type where that pays more (CR 609.4b).
fn quality_assign_options(groups: &[ManaGroup], owed: &ManaCost, how: &Spending) -> Vec<ActionOption> {
    let itself = how.as_itself();
    let mut out = Vec::new();
    for g in groups {
        for pay_snow in [false, true] {
            if if pay_snow { owed.snow == 0 || !pays(g, Symbol::Snow, how) } else { !pays_owed(g, owed, &itself) } { continue; }
            let mut option = ActionOption::simple(ActionKind::AssignMana);
            name_part(&mut option, g.from);
            option.mana = Some(g.mana);
            option.restriction = g.restriction;
            option.snow = g.snow;
            option.pay_snow = pay_snow;
            out.push(option);
        }
        // A unit the payer may spend as though it were another type (CR 609.4b) is offered so too, wherever that pays what it
        // would not as its own: which way it is spent is the payer's choice (CR 601.2h).
        let as_though = how.as_others(g);
        if as_though == 0 { continue; }
        for spent_as in Mana::ALL.into_iter().filter(|&t| as_though & (1 << t as u8) != 0 && pays_only_as(g, owed, t)) {
            let mut option = ActionOption::simple(ActionKind::AssignMana);
            name_part(&mut option, g.from);
            option.mana = Some(g.mana);
            option.restriction = g.restriction;
            option.snow = g.snow;
            option.spend_as = Some(spent_as);
            out.push(option);
        }
    }
    out
}

/// Advisory completions for shared scripted payment, using the exact same snow/type matching as the rules. Every
/// offered assignment remains legal; this does not hide a payer's choice to spend a different source or pay another symbol.
/// `told` is what the payment tells apart (`static_rules::mana_told_apart`).
pub(crate) fn viable_pool_assignments(state: &GameState, player: PlayerId, remaining: &ManaCost, options: &[ActionOption], told: &[ManaPart]) -> Vec<usize> {
    let mut groups: Vec<ManaGroup> = Vec::new();
    // What a unit of each group is offered as though it were (CR 609.4b): the payment's reading of it, as its options say.
    let mut as_though: Vec<u8> = Vec::new();
    let mut mapped = Vec::new();
    for (index, option) in options.iter().enumerate().filter(|(_, o)| o.kind == ActionKind::AssignMana) {
        let Some(mana) = option.mana else { continue };
        let from = named_part(told, option.source, option.rider, option.kinds);
        let at = match groups.iter().position(|g| g.mana == mana && g.snow == option.snow && g.restriction == option.restriction && g.from == from) {
            Some(at) => at,
            None => {
                let pick = cantrip_state::ManaPick::Quality { snow: option.snow, from, except: told };
                let n = state.mana_from_of(player).filter(|row| row.restriction == option.restriction && pick.takes(row))
                    .map(|row| row.pool.get(mana)).sum();
                groups.push(ManaGroup { mana, snow: option.snow, restriction: option.restriction, from, n });
                as_though.push(0);
                groups.len() - 1
            }
        };
        // A unit offered as though it were another type may be spent so (CR 609.4b).
        if let Some(t) = option.spend_as {
            as_though[at] |= 1 << t as u8;
        }
        mapped.push((index, at));
    }
    let how = Spending::PLAIN.telling_apart(groups.iter().any(|g| g.judged().is_some()));
    mapped.into_iter().filter_map(|(index, at)| {
        if groups[at].n == 0 { return None; }
        let option = &options[index];
        let mut with = groups.clone();
        with[at].n -= 1;
        let mut supply = group_supply(&with);
        for (unit, others) in supply.iter_mut().zip(&as_though) { unit.types |= others; }
        let pays = |rest: &ManaCost| Demand::shapes(rest, 1, &how).into_iter().any(|mut demand| {
            demand.retain(|d| d.n > 0);
            transports(&supply, &demand)
        });
        if option.pay_snow {
            return (option.snow && remaining.snow > 0 && pays(&ManaCost { snow: remaining.snow - 1, ..*remaining })).then_some(index);
        }
        // Spent as the option says, on any symbol but {S}.
        let mana = option.spend_as.unwrap_or(groups[at].mana);
        let unit = Unit { apart: groups[at].judged().is_some(), ..Unit::plain(mana) };
        unit_pays(&how, AnyMana::No, &ManaCost::ZERO, remaining, &unit).iter().any(|(rest, _)| pays(rest)).then_some(index)
    }).collect()
}

/// `n` units of `group`, which can't pay generic costs, noted in `spent`: by type, and how much from snow sources.
fn note_apart(spent: &mut (ManaPool, [u32; 6]), group: &ManaGroup, n: u32) {
    spent.0.0[group.mana as usize] += n;
    if group.snow { spent.1[group.mana as usize] += n; }
}

fn take_group(cx: &mut Cx, player: PlayerId, group: ManaGroup, n: u32, told: &[ManaPart], taken: &mut Vec<ManaTaken>, record: bool) -> u32 {
    crate::takeback::spend(cx, player, group.restriction, group.mana, n,
        cantrip_state::ManaPick::Quality { snow: group.snow, from: group.from, except: told }, taken, record)
}

/// The pool units that would pay something owed, as `how` spends them (`pays`), as `AssignMana` options, in the C# engine's
/// order: colorless first, then colors the cost does not name, then the colors it names. Ordinary mana a rule tells apart by its
/// source (`told`, each part with its mana, CR 106.3) is offered as that part's, after the ordinary mana of its kind no rule
/// tells apart.
fn assign_options(pool: &ManaPool, restricted: &[(ManaRestriction, ManaPool)], told: &[(ManaPart, ManaPool)], owed: &ManaCost, how: &Spending) -> Vec<ActionOption> {
    let named = |mana: Mana| {
        owed.symbols[mana as usize] > 0 || owed.hybrid.find(|(a, b)| a == mana || b == mana).is_some()
    };
    let pays = |mana: Mana, restriction: Option<ManaRestriction>| pays_owed(&ManaGroup { mana, snow: false, restriction, from: None, n: 1 }, owed, how);
    let order = [Mana::C, Mana::W, Mana::U, Mana::B, Mana::R, Mana::G];
    let mut out = Vec::new();
    // Restricted mana first, then the rest.
    for (restriction, pool) in restricted {
        for mana in order {
            if pool.get(mana) > 0 && pays(mana, Some(*restriction)) {
                let mut option = ActionOption::simple(ActionKind::AssignMana);
                option.mana = Some(mana);
                option.restriction = Some(*restriction);
                out.push(option);
            }
        }
    }
    for pass in 0..3 {
        for mana in order {
            let kind = if mana == Mana::C { 0 } else if named(mana) { 2 } else { 1 };
            if kind != pass || pool.get(mana) == 0 || !pays(mana, None) {
                continue;
            }
            let apart: u32 = told.iter().map(|(_, p)| p.get(mana)).sum();
            if pool.get(mana) > apart {
                let mut option = ActionOption::simple(ActionKind::AssignMana);
                option.mana = Some(mana);
                out.push(option);
            }
            for &(part, from) in told {
                if from.get(mana) > 0 {
                    let mut option = ActionOption::simple(ActionKind::AssignMana);
                    option.mana = Some(mana);
                    name_part(&mut option, Some(part));
                    out.push(option);
                }
            }
        }
    }
    out
}

/// The ordinary mana in `player`'s pool of each of the `told` parts (CR 106.3).
fn told_pools(cx: &Cx, player: PlayerId, told: &[ManaPart]) -> Vec<(ManaPart, ManaPool)> {
    let mut out: Vec<(ManaPart, ManaPool)> = told.iter().map(|&p| (p, ManaPool::default())).collect();
    for e in cx.s().mana_from_of(player) {
        if e.restriction.is_none()
            && let Some(at) = told.iter().position(|p| p.holds(e))
        {
            for m in 0..6 {
                out[at].1 .0[m] += e.pool.0[m];
            }
        }
    }
    out
}

/// Records what a payment for `on` spent, one `Event::ManaSpent` for each source it took mana from, in the order it first
/// took from each (CR 106.3, 601.2h).
fn record_spent(cx: &mut Cx, player: PlayerId, on: ObjectId, cast: bool, taken: &[ManaTaken]) {
    // The mana a source made as a Cave, or as a snow source, and the mana it made as neither are two records (CR 106.3,
    // 107.4h: what it was is captured as it produces the mana, and may differ from one time to the next), so each record is
    // all of one kind or none of it: what "mana from a snow source spent on" a cost is, by type, can be read back
    // (Illusionary Mask's {S}).
    let mut by: Vec<(ObjectId, u32, SourceKinds, ManaTally)> = Vec::new();
    for t in taken {
        let at = match by.iter().position(|&(source, rider, kinds, _)| (source, rider, kinds) == (t.source, t.rider, t.kinds)) {
            Some(at) => at,
            None => {
                by.push((t.source, t.rider, t.kinds, ManaTally::default()));
                by.len() - 1
            }
        };
        by[at].3.add(t.mana, t.n);
    }
    for (source, rider, kinds, mana) in by {
        let rides = cx.s().delayed.iter().find(|d| rider != 0 && d.when.rides_mana() == Some(rider)).map_or(CardId(0), |d| d.ability.card);
        // A rider's number fits (`GameState::new_mana_rider`).
        cx.record(Event::ManaSpent { player, source, on, cast, mana, kinds, rider: rider as u16, rides });
    }
}

/// Activating an ability of `source`, which has these characteristics as it is activated (CR 602.2b, 605.3a), as far as
/// restricted mana is concerned: its card types, subtypes and colors ("abilities of colorless Eldrazi", CR 105.2c); and
/// whether it is a permanent, for "abilities of [type]s" (CR 109.2), or a card in another zone, which only "abilities of
/// [type] sources" reads (CR 109.2c); and whether it is an equip ability (CR 702.6a).
/// `symbols`: whether its activation cost contains {X} or {C} (CR 602.2b, 107.3, 107.4c).
pub(crate) fn ability_payment(cx: &Cx, source: ObjectId, chars: &Chars, equip: bool, symbols: CostSymbols) -> ManaPayment {
    let on_battlefield = cx.s().obj(source).zone.is(ZoneKind::Battlefield);
    ManaPayment::Ability { source: chars.types, subtypes: chars.subtypes, colors: chars.colors, on_battlefield, equip, class_level: false, power_up: false, symbols }
}

/// `ability_payment` for the ability `def`, which says itself whether it is an equip ability, a class level ability (CR
/// 717.2a, 717.2c) or a power-up ability.
pub(crate) fn activation_payment(cx: &Cx, source: ObjectId, chars: &Chars, def: &ActivatedDef, symbols: CostSymbols) -> ManaPayment {
    match ability_payment(cx, source, chars, def.equip, symbols) {
        ManaPayment::Ability { source, subtypes, colors, on_battlefield, equip, symbols, .. } => {
            ManaPayment::Ability { source, subtypes, colors, on_battlefield, equip, class_level: def.class_level, power_up: def.power_up, symbols }
        }
        other => other,
    }
}

/// What mana `player` may spend on the activation of the ability `instance` of `source` as though it were mana of another kind
/// (CR 609.4b), for what is announced before its costs are paid (CR 601.2b by way of 602.2b, 605.3a): what the payment then asks
/// (`spend_any_now`). `equip` and `symbols` as `ability_payment` has them.
pub(crate) fn activation_any(cx: &Cx, player: PlayerId, source: ObjectId, equip: bool, symbols: CostSymbols, instance: AbilityInstance) -> AnyMana {
    static_rules::spend_any_mana_for(cx, player, source, || SpendingFor::Activating(ability_payment(cx, source, &cx.chars(source), equip, symbols), instance))
}

/// `activation_any` for the ability `def`, as `activation_payment` has it.
pub(crate) fn activation_any_of(cx: &Cx, player: PlayerId, source: ObjectId, def: &ActivatedDef, symbols: CostSymbols, instance: AbilityInstance) -> AnyMana {
    static_rules::spend_any_mana_for(cx, player, source, || SpendingFor::Activating(activation_payment(cx, source, &cx.chars(source), def, symbols), instance))
}

/// What paying for `source` is, as far as restricted mana is concerned (CR 106.6): casting it, when it is a spell on the
/// stack being cast; activating one of its abilities; or anything else. Only casting a spell is limited to spells (CR
/// 601.2g): paying "unless its controller pays" (CR 118.12) or a copy's cost for the spell on the stack is not casting it;
/// and only an ability's activation is activating one (CR 602.2b, 605.3a), never a special action (CR 116.2). An
/// ability's source is judged as it was activated (`Paying::Activating`), however its costs have moved it since (an ability
/// of a land card in the hand is an ability of a land source).
/// Whether the cost contains {X} or {C} is the payment's own word (`Paying`), kept as it determined the cost: a spell's total cost
/// (CR 601.2f), an activation cost (CR 602.2b), a special action's or a resolving cost (CR 107.3).
pub(crate) fn payment_for(cx: &Cx, player: PlayerId, source: ObjectId, purpose: Paying) -> ManaPayment {
    match purpose {
        Paying::Casting { symbols } if cx.s().obj(source).zone.is(ZoneKind::Stack) => {
            // Only what some of the player's mana is limited by is worked out.
            spell_payment(cx, player, source, SpellReads::of(cx.s().restricted_of(player).map(|(r, _)| r)), symbols)
        }
        Paying::Activating(payment, _) => payment,
        Paying::CumulativeUpkeep => ManaPayment::CumulativeUpkeep,
        Paying::Unlocking => ManaPayment::UnlockDoor,
        // The permanent is a creature as it is turned up (CR 116.2b, 708.2a), as "turn creatures face up" reads it.
        Paying::TurningUp { morph_or_manifested, symbols } => {
            ManaPayment::TurnFaceUp { creature: cx.chars(source).types.has(CardType::Creature), morph_or_manifested, symbols }
        }
        Paying::Casting { symbols } | Paying::Other { symbols } => ManaPayment::Other { symbols },
    }
}

/// What paying for `source` is, as a "spend mana as though it were mana of any color" rule asks (CR 609.4b), as `payment_for`
/// judges it: casting a spell only while it is a spell on the stack being cast; activating an ability with its source as it
/// was when the activation began, however its costs have moved it since (CR 602.2a, 113.7a), and the ability as it had it then.
pub(crate) fn spending_for(cx: &Cx, source: ObjectId, purpose: Paying) -> SpendingFor {
    match purpose {
        Paying::Casting { .. } if cx.s().obj(source).zone.is(ZoneKind::Stack) => SpendingFor::Casting,
        Paying::Activating(payment, ability) => SpendingFor::Activating(payment, ability),
        _ => SpendingFor::Other,
    }
}

/// What of a spell the mana at hand is limited by that takes working out (CR 106.6), and is worked out only where some of it asks
/// (`ManaRestriction::reads_subtypes_or_colors`, `ManaRestriction::reads_freerunning`).
#[derive(Clone, Copy)]
pub(crate) struct SpellReads {
    pub(crate) subtypes: bool,
    pub(crate) freerunning: bool,
}

impl SpellReads {
    const NONE: SpellReads = SpellReads { subtypes: false, freerunning: false };

    pub(crate) fn of(restrictions: impl Iterator<Item = ManaRestriction>) -> SpellReads {
        restrictions.fold(SpellReads::NONE, |reads, r| SpellReads {
            subtypes: reads.subtypes || r.reads_subtypes_or_colors(),
            freerunning: reads.freerunning || r.reads_freerunning(),
        })
    }
}

/// Casting `spell`, a spell on the stack, as it is there (CR 601.2g): its card types, supertypes, mana value with X as
/// announced (CR 202.3e: 0 for a copy with no mana cost or of a back face, CR 707.9b, 202.3b, and for a face-down spell,
/// CR 708.4; the cast half's alone, CR 709.3b), whether its mana cost has {X} and the zone it was cast from (CR 601.2a), its
/// colors (CR 105.2: a face-down spell's none, CR 708.2) and whether it has devoid; its subtypes, and whether it has freerunning (as its controller's
/// spell, whoever pays), only where some mana at hand `reads` them; `symbols`, whether its total cost contains {X} or {C} (CR
/// 601.2f), as the cast determined it.
pub(crate) fn spell_payment(cx: &Cx, payer: PlayerId, spell: ObjectId, reads: SpellReads, symbols: CostSymbols) -> ManaPayment {
    let chars = cx.chars(spell);
    let subtypes = if reads.subtypes { chars.subtypes } else { SubtypeSet::NONE };
    ManaPayment::Spell {
        types: chars.types,
        subtypes,
        colors: chars.colors,
        legendary: chars.supertypes.legendary,
        mana_value: cx.mana_value(spell),
        x: cx.mana_cost(spell).x > 0,
        from: cx.s().obj(spell).cast_from.unwrap_or(ZoneKind::Stack),
        own_card: cx.s().obj(spell).owner == payer,
        commander: cx.s().obj(spell).commander && cx.s().obj(spell).owner == payer,
        card: cast_card(cx, payer, spell),
        // Its card's flashback, as it was in the graveyard: read as the cast began (`CastFor::had_flashback`).
        flashback: cx.g.cast_for.get().is_some_and(|cast| cast.spell == spell && cast.had_flashback),
        face_down: cx.s().obj(spell).face_down,
        kicked: is_kicked(cx, spell, cx.s().obj(spell).kicked),
        freerunning: reads.freerunning && spell_has_way(cx, spell, WayKind::Freerunning),
        devoid: chars.keywords.has(Keyword::Devoid),
        symbols,
    }
}

/// Whether `spell`, a spell on the stack with a cost given as `CardDef::kicker` or an optional kicker announced `times` times (CR
/// 601.2b), was kicked (CR 702.33d): the face it is cast as must print a kicker, since buyback's and offspring's costs are held as one.
pub(crate) fn is_kicked(cx: &Cx, spell: ObjectId, times: u32) -> bool {
    times > 0 && cx.card(cx.cards().current(cx.s().obj(spell))).prints_kicker()
}

/// The card `spell` was cast from, as the object it was before it was put on the stack (CR 601.2a, 400.7), where the payer
/// has mana limited to that one card (`ManaRestriction::Card`): the card such mana names that became this spell. An object
/// becomes one other at most, so no two such cards are this spell's. `ObjectId::NONE` where no mana at hand names it.
fn cast_card(cx: &Cx, payer: PlayerId, spell: ObjectId) -> ObjectId {
    if !cx.s().has_restricted_mana(payer) {
        return ObjectId::NONE;
    }
    cx.s()
        .restricted_of(payer)
        .filter_map(|(r, _)| r.names_card())
        .find(|&card| card != ObjectId::NONE && cx.s().obj(card).became == Some(spell))
        .unwrap_or(ObjectId::NONE)
}

/// The restriction a mana ability of `source` puts on the mana it adds (CR 106.6), asked while the ability's text is read
/// (`ability_text`): a subtype its text names is read through its words (CR 612: Artificial Evolution makes Maelstrom of the Spirit Dragon's mana for Elf spells),
/// and "the chosen type" is the creature type chosen for it as it entered (CR 607.2a, 614.12a), or none if none was. "That
/// color", the chosen one, is read the same way (Throne of Eldraine): with none chosen the mana may be spent on nothing.
pub fn restriction_from(cx: &Cx, source: ObjectId, restriction: ManaRestriction, by: Option<Linked>) -> ManaRestriction {
    let read = |subtypes: SubtypeSet| {
        let words = Query::words(cx, source);
        subtypes.iter().fold(SubtypeSet::NONE, |set, t| set.with(words.subtype(t)))
    };
    // "If that mana is spent on a Dragon creature spell" (Carnelian Orb of Dragonkind): its subtypes read the same way.
    if let ManaRestriction::SubtypeGainsHaste(subtypes) = restriction {
        return ManaRestriction::SubtypeGainsHaste(read(subtypes));
    }
    if let ManaRestriction::OnlySpellsSubtypeGainsHaste(subtypes) = restriction {
        return ManaRestriction::OnlySpellsSubtypeGainsHaste(read(subtypes));
    }
    if let ManaRestriction::MonocoloredSpells(None) = restriction {
        let chosen = cx.s().chosen_color(by.unwrap_or_else(|| cx.text_linked(source)));
        return chosen.map_or(ManaRestriction::Nothing, |c| ManaRestriction::MonocoloredSpells(Some(c)));
    }
    let ManaRestriction::Subtypes(mut s) = restriction else { return restriction };
    if s.chosen {
        let chosen = cx.s().chosen_subtype(by.unwrap_or_else(|| cx.text_linked(source)));
        s.subtypes = chosen.map_or(SubtypeSet::NONE, |t| SubtypeSet::of(&[t]));
        s.chosen = false;
    } else {
        s.subtypes = read(s.subtypes);
    }
    ManaRestriction::Subtypes(s)
}

/// What mana under `restriction` does to what it is spent on, paying for `source` (CR 106.6): what any such mana does
/// (`ManaRestriction::effects`), or, for mana whose effect depends on it (`effects_ask_payment`: Carnelian Orb of
/// Dragonkind's haste for a Dragon creature spell), what it does to this payment, the spell's subtypes worked out.
fn spent_effects(cx: &Cx, player: PlayerId, source: ObjectId, purpose: Paying, restriction: ManaRestriction) -> u32 {
    if !restriction.effects_ask_payment() {
        return restriction.effects();
    }
    let payment = match purpose {
        Paying::Casting { symbols } if cx.s().obj(source).zone.is(ZoneKind::Stack) => spell_payment(cx, player, source, SpellReads { subtypes: true, ..SpellReads::NONE }, symbols),
        _ => payment_for(cx, player, source, purpose),
    };
    restriction.effects_on(&payment)
}

/// How `player` may spend mana on the payment for `source` (`Paying`), `any` and `as_though` what they may spend it as though it
/// were (CR 609.4b, `spend_any_now`): what it pays for is worked out only where some of their mana is restricted (CR 106.6).
pub(crate) fn spending(cx: &Cx, player: PlayerId, source: ObjectId, purpose: Paying, any: AnyMana, as_though: AsThough) -> Spending {
    let payment = payment_now(cx, player, source, purpose);
    // Where some of it is restricted, whether some can't pay generic costs.
    let apart = payment.is_some() && holds_apart(cx, player);
    Spending::new(payment, any, as_though).telling_apart(apart).only_from(mana_only_from(cx, source, purpose))
}

/// What the source of all the mana spent on `source` must have been as it produced it, one of these kinds (CR 106.3): what the text of
/// a spell being cast says of it (CR 113.6e, 601.2h, `CardDef::mana_only_from`), read as it is paid for; none for anything else, and
/// for a face-down spell, which has no text (CR 708.2a).
pub(crate) fn mana_only_from(cx: &Cx, source: ObjectId, purpose: Paying) -> SourceKinds {
    if !purpose.casting() {
        return SourceKinds::NONE;
    }
    let spell = cx.s().obj(source);
    if !spell.zone.is(ZoneKind::Stack) || spell.face_down {
        return SourceKinds::NONE;
    }
    cx.cards().texts(cx.s(), spell).fold(SourceKinds::NONE, |kinds, card| kinds.and(cx.card(card).mana_only_from))
}

/// Whether some mana in `player`'s pool can't pay generic costs (CR 106.6, `ManaRestriction::pays_generic`).
fn holds_apart(cx: &Cx, player: PlayerId) -> bool {
    cx.s().restricted_of(player).any(|(r, pool)| !r.pays_generic() && !pool.is_empty())
}

/// How much of `player`'s pool could pay generic mana on what `how` pays for (CR 107.4b, 106.6).
pub(crate) fn generic_payable(cx: &Cx, player: PlayerId, how: &Spending) -> u32 {
    if how.by_source() {
        return quality_groups(cx, player, how, &[]).iter().filter(|g| g.judged().is_none()).map(|g| g.n).sum();
    }
    let restricted = restricted_for(cx, player, how).into_iter().filter(|(r, _)| r.pays_generic()).map(|(_, pool)| pool.total());
    cx.s().player(player).pool.total() + restricted.sum::<u32>()
}

/// What paying for `source` is (`payment_for`), where some of `player`'s mana is restricted (CR 106.6); none where none is.
pub(crate) fn payment_now(cx: &Cx, player: PlayerId, source: ObjectId, purpose: Paying) -> Option<ManaPayment> {
    let restricted = cx.s().has_restricted_mana(player) || cx.s().mana_from_of(player).any(|m| m.restriction.is_some());
    restricted.then(|| payment_for(cx, player, source, purpose))
}

/// The restricted mana `player` has that `how` may spend, with its restriction.
fn restricted_for(cx: &Cx, player: PlayerId, how: &Spending) -> Vec<(ManaRestriction, ManaPool)> {
    if !cx.s().has_restricted_mana(player) {
        return Vec::new();
    }
    cx.s().restricted_of(player).filter(|&(restriction, _)| how.admits(Some(restriction))).collect()
}

/// The pool a cost may be paid from as `how` spends mana: unrestricted mana and the restricted mana that may pay for it.
pub(crate) fn spendable(cx: &Cx, player: PlayerId, how: &Spending) -> ManaPool {
    if how.by_source() {
        return quality_groups(cx, player, how, &[]).iter().fold(ManaPool::default(), |mut pool, g| {
            pool.0[g.mana as usize] += g.n;
            pool
        });
    }
    let mut pool = cx.s().player(player).pool;
    for (_, restricted) in restricted_for(cx, player, how) {
        for m in Mana::ALL {
            pool.0[m as usize] += restricted.0[m as usize];
        }
    }
    pool
}

/// Takes `spent` out of the pool, restricted mana first (it is what the C# engine prefers spending), each unit's source
/// pushed onto `taken`. What the mana taken does to what it pays for (`ManaRestriction::effects`).
#[allow(clippy::too_many_arguments)]
fn take_mana(cx: &mut Cx, player: PlayerId, source: ObjectId, purpose: Paying, how: &Spending, spent: &[u32; 6], taken: &mut Vec<ManaTaken>, record: bool) -> u32 {
    let restricted = restricted_for(cx, player, how);
    let mut used = 0u32;
    for mana in Mana::ALL {
        let mut need = spent[mana as usize];
        for (restriction, _) in &restricted {
            let take = crate::takeback::spend(cx, player, Some(*restriction), mana, need, cantrip_state::ManaPick::Any, taken, record);
            if take > 0 {
                used = mana_effects_with(used, spent_effects(cx, player, source, purpose, *restriction), take);
            }
            need -= take;
        }
        if need > 0 {
            crate::takeback::spend(cx, player, None, mana, need, cantrip_state::ManaPick::Any, taken, record);
        }
    }
    used
}

/// What besides mana may pay a total cost (CR 601.2f-h): the parts whose objects pay for mana (`PayRule::for_mana`: convoke,
/// delve, improvise, a waterbend cost's taps), and whether mana may be spent on it at all ("You can't spend mana to cast this
/// spell", CR 601.2h).
#[derive(Clone, Copy)]
pub(crate) struct Helpers<'a> {
    /// The parts whose objects pay for mana (`PayRule::for_mana`), paid with the mana (`pay_mana_used`): the receipt of an object
    /// one takes names its place among them (`CostOrigin::ManaTotal`, `CostPart`). None but where something may.
    pub for_mana: pay::PayParts,
    /// How many waterbend costs the payment pays, whatever they come to (a waterbend {X} announced as 0 is still one): each is a
    /// waterbend, recorded as the whole payment is made (CR 701.67c).
    pub waterbends: u32,
    pub no_mana: bool,
    /// What the mana pays for (CR 106.6): casting `source`, a spell (CR 601.2g), activating one of its abilities (CR
    /// 602.2b, 605.3a), or anything else.
    pub purpose: Paying,
    /// The attacking creatures whose cost to attack this pays (CR 508.1h-j), for the question to name.
    pub attackers: &'a [ObjectId],
    /// The blocking creatures whose cost to block this pays (CR 509.1d-f), for the question to name.
    pub blockers: &'a [ObjectId],
    /// The life the total cost asks besides its mana (CR 119.4, 601.2h), paid with it once the mana is: for the question to
    /// say.
    pub life: u32,
    /// What a permission to cast the spell lets pay for it (CR 609.4b): mana of any type pays any of its symbols, mana as
    /// though of any color all but {C}.
    pub any: AnyMana,
    /// The static ability of a permanent or an emblem `any` is given by, "you may cast ... and mana of any type can be spent
    /// to cast those spells" (Tinybones, Bauble Burglar's, CR 604.1): it applies only while it is there (CR 611.3a), so it
    /// is asked again as each unit is spent (`spend_any_now`), with the player who controlled it as the paying began, who need
    /// not be the payer (Ian Malcolm, Chaotician lets each player cast). `None` where `any` is an effect's, which lasts (Gonti's).
    pub any_by: Option<(Grant, PlayerId)>,
    /// The symbols of the total that are the spell's mana cost's (CR 601.2f), kept apart from its additional costs and cost
    /// increases for a rule that reaches only them (`EffectKind::ManaCostRuleForOneSpell`, CR 609.4b: "to pay that spell's mana
    /// cost"), and what that rule lets be spent on them (`mana_cost_any`). `ManaCost::ZERO` and `AnyMana::No` for every other
    /// payment. A rule for one spell is used up by a payment that could not have been made without it
    /// (`use_up_mana_cost_spend_rule`).
    pub mana_cost: ManaCost,
    pub mana_cost_any: AnyMana,
    /// The time for activating mana abilities is over (CR 601.2g): the payment of a spell with assist, whose players each had
    /// a window of their own before anything was paid (CR 702.132a).
    pub abilities_closed: bool,
    /// Which step of a payment with assist this is (CR 702.132a), for the question to say.
    pub assist: AssistStep,
    /// A mana ability's payment of its own mana cost (CR 605.3a): what it does is recorded, step by step, for a take-back
    /// that keeps the mana abilities it was paid with (`takeback::Run`).
    pub mana_ability: bool,
    /// The other objects a resolution's "exile it" (`Cost::exile_self`) exiles with its source: every object a merged
    /// permanent became (CR 731.3c). They are exiled together with it, and none of them pays another part (CR 118.3).
    pub exiled_with_source: &'a [ObjectId],
    /// What the text of the spell being cast says may pay its X (`CardDef::x_mana`, "Spend only black mana on X"), read
    /// through the spell's words as the mana is paid (`x_mana_as_paid`, CR 611.3a), never as X was announced. `XMana::ANY`
    /// for every other payment: an activated ability keeps the words it was put on the stack with (CR 113.7a), so what was
    /// read as its X was announced still holds.
    pub x_mana: XMana,
    /// The symbols of the total announced to be paid with life rather than their mana (CR 601.2h, `announce_symbol_life`),
    /// already taken out of the mana owed: their life is paid with the mana (`pay_mana_inner`). `SymbolLifePaid::NONE` for
    /// a payment that announces its own as it begins (one with its mana abilities' window still to come).
    pub symbol_life: SymbolLifePaid,
}

impl Helpers<'_> {
    /// The blockers a payment of a cost to block names (`RequestKind::PayCosts::blockers`), none for any other payment.
    #[allow(clippy::box_collection)]
    pub(super) fn blockers_asked(&self) -> Option<Box<Vec<ObjectId>>> {
        (!self.blockers.is_empty()).then(|| Box::new(self.blockers.to_vec()))
    }
}

impl Helpers<'static> {
    pub const NONE: Helpers<'static> =
        Helpers { for_mana: pay::PayParts::NONE, waterbends: 0, no_mana: false, purpose: Paying::OTHER, attackers: &[], blockers: &[], life: 0, any: AnyMana::No, any_by: None, mana_cost: ManaCost::ZERO, mana_cost_any: AnyMana::No, abilities_closed: false, assist: AssistStep::None, mana_ability: false, exiled_with_source: &[], x_mana: XMana::ANY, symbol_life: SymbolLifePaid::NONE };
}

/// What a mana payment is for, as far as restricted mana is concerned (CR 106.6): see `payment_for`. Each says whether the
/// cost paid contains {X} or {C} (`ManaPayment::symbols`, CR 107.3, 107.4c), as the payment that determined the cost found it: an
/// ability's in its `ManaPayment`.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Paying {
    /// Casting a spell: `symbols`, whether its total cost contains {X} or {C} (CR 601.2f, `ManaPayment::Spell::symbols`).
    Casting { symbols: CostSymbols },
    /// Activating an ability, its source as it was when the activation began, and which ability of it that is, as it had it
    /// then (CR 602.2a, 113.7a).
    Activating(ManaPayment, AbilityInstance),
    CumulativeUpkeep,
    /// Unlocking a door (CR 709.5e), a special action (CR 116.2): only mana limited to unlocking doors is limited to it.
    Unlocking,
    /// Turning a face-down permanent face up (CR 116.2b, 702.37e, 702.168d, 701.40b, 701.58b), a special action: only mana limited
    /// to turning permanents face up is limited to it. `morph_or_manifested`: for a morph cost, or for the mana cost of a manifested
    /// creature (`ManaPayment::TurnFaceUp::morph_or_manifested`).
    TurningUp { morph_or_manifested: bool, symbols: CostSymbols },
    Other { symbols: CostSymbols },
}

impl Paying {
    /// Anything else, for a cost with no {X} and no {C}.
    pub const OTHER: Paying = Paying::Other { symbols: CostSymbols::NONE };

    /// Whether it is casting a spell (CR 601.2).
    pub fn casting(self) -> bool {
        matches!(self, Paying::Casting { .. })
    }
}

impl Helpers<'_> {
    /// Whether anything besides mana may pay (`for_mana`).
    pub fn any(&self) -> bool {
        !self.for_mana.is_empty()
    }
}

/// The pips of a cost a creature tapped for convoke may pay (CR 702.51a): a colored symbol of a color it has, or either
/// color of a hybrid symbol it has one of. Colorless is not a color, so never {C} (CR 105.1).
fn convoke_pips(cost: &ManaCost) -> Vec<[Option<Mana>; 2]> {
    let mut pips = Vec::new();
    for mana in Mana::ALL {
        for _ in 0..cost.symbols[mana as usize] {
            pips.push([Some(mana), None]);
        }
    }
    for (a, b) in cost.hybrid.iter() {
        pips.push([Some(a), Some(b)]);
    }
    pips
}

/// Which creature (by index) pays each pip when as many pips as possible are paid by creatures of their colors.
fn convoke_match(pips: &[[Option<Mana>; 2]], creatures: &[ColorSet]) -> Vec<Option<usize>> {
    fn accepts(pip: &[Option<Mana>; 2], colors: ColorSet) -> bool {
        pip.iter().flatten().any(|m| m.color().is_some_and(|c| colors.has(c)))
    }
    fn assign(p: usize, pips: &[[Option<Mana>; 2]], creatures: &[ColorSet], paid_by: &mut [Option<usize>], seen: &mut [bool]) -> bool {
        for c in 0..creatures.len() {
            if seen[c] || !accepts(&pips[p], creatures[c]) {
                continue;
            }
            seen[c] = true;
            let holder = paid_by.iter().position(|&x| x == Some(c));
            if holder.is_none_or(|q| assign(q, pips, creatures, paid_by, seen)) {
                paid_by[p] = Some(c);
                return true;
            }
        }
        false
    }
    let mut paid_by = vec![None; pips.len()];
    for p in 0..pips.len() {
        let mut seen = vec![false; creatures.len()];
        assign(p, pips, creatures, &mut paid_by, &mut seen);
    }
    paid_by
}

/// What is left of a cost once creatures with these colors have been tapped for convoke (CR 702.51a): each pays a
/// symbol of a color it has where one can, and {1} otherwise, which leaves the most for mana to pay.
pub(crate) fn convoked(cost: &ManaCost, creatures: &[ColorSet]) -> ManaCost {
    if creatures.is_empty() {
        return *cost;
    }
    let pips = convoke_pips(cost);
    let paid_by = convoke_match(&pips, creatures);
    let matched = paid_by.iter().flatten().count();
    let mut left = *cost;
    left.generic = left.generic.saturating_sub((creatures.len() - matched) as u32);
    // The pips come in the cost's order, colored symbols first and hybrid symbols after.
    let mut at = 0;
    for mana in Mana::ALL {
        let mut kept = 0;
        for _ in 0..cost.symbols[mana as usize] {
            if paid_by[at].is_none() {
                kept += 1;
            }
            at += 1;
        }
        left.symbols[mana as usize] = kept;
    }
    // Each hybrid symbol a creature did not pay is left.
    left.hybrid = Hybrids::NONE;
    for pair in cost.hybrid.iter() {
        if paid_by[at].is_none() {
            left.hybrid.add(pair, 1);
        }
        at += 1;
    }
    left
}

/// What each way creatures with these colors, tapped for convoke, could pay `cost` leaves of it (CR 702.51a), each once: `convoked`'s
/// first, then the others - whichever symbols they pay, which is the payer's choice. A creature pays {1} where it could pay a symbol
/// only where that may matter (`apart`: some mana can't pay generic costs, or X's part): any other mana that pays the symbol pays {1}
/// too. A way in which one of them is left nothing to pay is none. As many ways at most as there are ways to pay some of each kind of symbol, however many the creatures.
pub(crate) fn convoked_ways(cost: &ManaCost, creatures: &[ColorSet], apart: bool) -> Vec<ManaCost> {
    let first = convoked(cost, creatures);
    let has = |colors: ColorSet, m: Mana| m.color().is_some_and(|c| colors.has(c));
    let kinds = |colors: ColorSet| {
        Mana::ALL.into_iter().filter(|&m| cost.symbols[m as usize] > 0 && has(colors, m)).count() + cost.hybrid.kinds().filter(|&((a, b), _)| has(colors, a) || has(colors, b)).count()
    };
    if creatures.iter().all(|&colors| kinds(colors) <= usize::from(!apart)) {
        return vec![first];
    }
    let mut ways = vec![*cost];
    for &colors in creatures {
        let mut seen = std::collections::HashSet::new();
        let mut next: Vec<ManaCost> = Vec::new();
        for cost in &ways {
            let mut pays: Vec<ManaCost> = Vec::new();
            for m in Mana::ALL.into_iter().filter(|&m| has(colors, m) && cost.symbols[m as usize] > 0) {
                let mut left = *cost;
                left.symbols[m as usize] -= 1;
                pays.push(left);
            }
            for (pair, _) in cost.hybrid.kinds().filter(|&((a, b), _)| has(colors, a) || has(colors, b)) {
                let mut left = *cost;
                left.hybrid.remove(pair);
                pays.push(left);
            }
            if cost.generic > 0 && (apart || pays.is_empty()) {
                pays.push(ManaCost { generic: cost.generic - 1, ..*cost });
            }
            next.extend(pays.into_iter().filter(|&left| seen.insert(left)));
        }
        ways = next;
    }
    std::iter::once(first).chain(ways.into_iter().filter(|&left| left != first)).collect()
}

/// Whether creatures with these colors could all be tapped for convoke towards a cost: each paying a different symbol
/// of a color it has, and the rest no more than the generic mana.
fn can_convoke(cost: &ManaCost, creatures: &[ColorSet]) -> bool {
    let pips = convoke_pips(cost);
    let matched = convoke_match(&pips, creatures).iter().flatten().count();
    creatures.len() - matched <= cost.generic as usize
}

/// What the parts that pay for mana (`Helpers::for_mana`) have taken so far, carried out together once the payment is made
/// (`commit_for_mana`): what was tapped is tapped as it is chosen and told together then (CR 601.2h, 603.2c), what is moved
/// (delve's cards) is moved together then. Each with its part's place, for its receipt.
#[derive(Default)]
pub(crate) struct PaidForMana {
    tapped: Vec<Event>,
    receipts: Vec<(ObjectId, usize)>,
    moving: Vec<(ObjectId, usize)>,
}

impl PaidForMana {
    /// Whether they have taken anything yet to be carried out.
    pub(super) fn is_empty(&self) -> bool {
        self.tapped.is_empty() && self.moving.is_empty()
    }

    /// What they have taken that is yet to be carried out: what was tapped, then what is to be moved.
    pub(super) fn objects(&self) -> Vec<ObjectId> {
        let tapped = self.tapped.iter().filter_map(|event| match event { Event::Tapped { permanent, .. } => Some(*permanent), _ => None });
        tapped.chain(self.moving.iter().map(|&(id, _)| id)).collect()
    }

    /// What the parts moving cards took, in order (`Payment::taken`), for what another may take.
    fn taken(&self) -> Vec<ObjectId> {
        let mut taken: Vec<ObjectId> = self.moving.iter().map(|&(id, _)| id).collect();
        taken.sort_unstable();
        taken
    }
}

/// An object that could pay something of what is owed instead of mana right now (`pay_candidates`): its option, and the place of
/// the part it is offered for among `Helpers::for_mana`.
struct Candidate {
    option: ActionOption,
    place: usize,
}

/// The objects that could pay something of `costs` instead of mana right now (CR 601.2h): what each part that pays for mana may take
/// (`Helpers::for_mana`, its `takes` less what the rules forbid it, `bans`) that would pay something - a part that pays {1} alone
/// while generic mana is owed, one that pays a symbol of its object's colors (convoke) where it and the objects taken for it
/// before could all pay a different symbol of the total (`can_convoke`, against one of `costs`, what the mana spent may have left), a part with a number of its own
/// (waterbend's) while it has taken fewer than that (`took`). Each object is tapped or moved for one part only (CR 601.2h, 118.3),
/// as the payer chooses: it is offered for each part that may take it, but for a part with a number of its own where one without
/// pays the same {1} of any of the generic mana (improvise's artifact for a waterbend cost). In the order their zones list them -
/// the graveyard's cards, then the permanents - each object's parts in their order, as the `PAY_*` index of its part
/// (`ForMana::offered`).
#[allow(clippy::too_many_arguments)]
fn pay_candidates(
    cx: &Cx,
    player: PlayerId,
    source: ObjectId,
    helpers: &Helpers,
    scope: PaymentScope,
    costs: &[ManaCost],
    tapped: &[ColorSet],
    paid: &PaidForMana,
    took: &[u32; pay::PayParts::MOST],
) -> Vec<Candidate> {
    let taken = paid.taken();
    // `convoked`'s way leaves the most generic mana, for what pays only that.
    let generic = costs.iter().any(|cost| convoked(cost, tapped).generic > 0);
    let mut takes: Vec<(usize, pay::ForMana, pay::Take)> = Vec::new();
    for (place, part) in helpers.for_mana.iter().enumerate() {
        let Some(for_mana) = part.rule.for_mana else { continue };
        if !for_mana.colors && !generic || for_mana.own && took[place] >= part.n {
            continue;
        }
        let paying = scope.paying(source, player, &part, &taken);
        takes.push((place, for_mana, bans::takes(cx, scope.paid_for(), &paying, part.rule)));
    }
    if takes.is_empty() {
        return Vec::new();
    }
    // The objects in the order their zones list them: the graveyard's, then the permanents, then any other.
    let graveyard = cx.s().zone(Zone::graveyard(player));
    let permanents = cx.permanents_of(player);
    let mut order: Vec<ObjectId> = Vec::new();
    for &id in graveyard.iter().chain(permanents.iter()) {
        if takes.iter().any(|(_, _, t)| t.from.contains(&id)) && !order.contains(&id) {
            order.push(id);
        }
    }
    for (_, _, take) in &takes {
        for &id in &take.from {
            if !order.contains(&id) {
                order.push(id);
            }
        }
    }
    let mut out: Vec<Candidate> = Vec::new();
    for id in order {
        let at = out.len();
        for (place, for_mana, take) in &takes {
            if !take.from.contains(&id) {
                continue;
            }
            if for_mana.colors {
                let mut with = tapped.to_vec();
                with.push(cx.chars(id).colors);
                if !costs.iter().any(|cost| can_convoke(cost, &with)) {
                    continue;
                }
            }
            let kind = if helpers.for_mana.iter().nth(*place).is_some_and(|p| p.rule.does.act == pay::Act::Tap) { ActionKind::TapToPay } else { ActionKind::ExileToPay };
            out.push(Candidate { option: ActionOption::on(kind, id, for_mana.offered), place: *place });
        }
        // A part with a number of its own pays only the generic mana another without one pays as well: the object is offered for
        // that other alone.
        let generic_any = out[at..].iter().any(|c| takes.iter().any(|(p, f, _)| *p == c.place && !f.colors && !f.own));
        if generic_any {
            let mut i = at;
            while i < out.len() {
                if takes.iter().any(|(p, f, _)| *p == out[i].place && f.own) { out.remove(i); } else { i += 1; }
            }
        }
    }
    out
}

/// Carries out what the parts that pay for mana took (`PaidForMana`) as their simultaneous groups: the taps told together (CR
/// 603.2c), the receipts of what was tapped, what was set apart to be moved paid by its part (`PayRule::pay`: delve's exile),
/// and their receipts, each by the object it was (CR 400.7).
pub(super) fn commit_for_mana(cx: &mut Cx, player: PlayerId, source: ObjectId, scope: PaymentScope, parts: &pay::PayParts, paid: &mut PaidForMana) -> R<()> {
    if !paid.tapped.is_empty() { cx.emit_batch(&paid.tapped, None); paid.tapped.clear(); }
    for (object, place) in paid.receipts.drain(..) { scope.record(cx, source, object, CostOrigin::ManaTotal, CostPart(place)); }
    if !paid.moving.is_empty() {
        let moving = std::mem::take(&mut paid.moving);
        for (place, part) in parts.iter().enumerate() {
            let objects: Vec<ObjectId> = moving.iter().filter(|&&(_, p)| p == place).map(|&(id, _)| id).collect();
            if objects.is_empty() { continue; }
            let paying = scope.paying(source, player, &part, &[]);
            (part.rule.pay)(cx, &paying, &objects)?;
        }
        for (object, place) in moving { scope.record(cx, source, object, CostOrigin::ManaTotal, CostPart(place)); }
    }
    Ok(())
}

/// Commit the units spent so far before another cost may inspect the game, then resume that cost's scheduler. Whether the
/// position changed meanwhile (`GameState::epoch`): another part of the cost paid can change what the mana may be spent as
/// (`spend_any_now`); going straight back to the mana does not.
fn checkpoint_mana(cx: &mut Cx, player: PlayerId, source: ObjectId, purpose: Paying, taken: &mut Vec<ManaTaken>, paid: &mut PaidForMana, checkpoint: &mut Option<&mut dyn FnMut(&mut Cx, &mut PaidForMana) -> R<bool>>) -> R<bool> {
    let Some(hook) = checkpoint.as_deref_mut() else { return Ok(false) };
    let cast = purpose.casting() && cx.s().obj(source).zone.is(ZoneKind::Stack);
    record_spent(cx, player, source, cast, taken);
    taken.clear();
    let epoch = cx.s().epoch;
    if !hook(cx, paid)? { *checkpoint = None; }
    Ok(cx.s().epoch != epoch)
}

/// What `player` may spend as though it were mana of another kind on the payment for `source` at this moment (CR 609.4b): the
/// cast's own permission's (`Helpers::any`) and the static abilities' of the battlefield. It is how the mana may be spent,
/// so it is read as each unit is spent (CR 118.3a), never once for the whole payment: a static ability's effect applies only
/// while the ability is there (CR 611.3a), and a permanent that gave it sacrificed for mana in the payment's window (CR
/// 601.2g), or as another part of the cost paid between units (CR 601.2h: in any order), lets no unit after be spent so,
/// while one spent before was paid as it was (CR 609.4b: it doesn't change what was spent).
///
/// With it, for each type of mana the other types the payer may spend it as though it were (`static_rules::spend_as_though`:
/// Sunglasses of Urza, and for its own abilities Quicksilver Elemental), read with it from the same permanents: all zero, and not
/// asked, while no permanent has such a rule.
/// Both are the payment's `Spending` (`mana::spending`), with what it pays for as it is now (`payment_now`).
pub(crate) fn spend_any_now(cx: &Cx, player: PlayerId, source: ObjectId, helpers: &Helpers) -> Spending {
    // A permanent's permission gone, or no longer its controller's (CR 109.5, 611.3a), lets nothing.
    let gone = helpers.any_by.is_some_and(|(g, controller)| !exile_casts_of(cx.cards(), cx.s(), &cx.g.log).iter().any(|c| c.grant == g && c.controller == controller));
    let given = if gone { AnyMana::No } else { helpers.any };
    let spenders = static_rules::any_mana_spenders(cx);
    let asked = SpendingAsked { player, source: Some(source), purpose: spending_for(cx, source, helpers.purpose) };
    let any = given.max(static_rules::lets_spend_any_mana(cx, &spenders, &asked));
    // What a resolved effect lets be spent on the ability being activated ("spend blue mana as though ... to activate those abilities").
    let own = match helpers.purpose {
        Paying::Activating(_, instance) => static_rules::activating_as_though(cx, player, source, instance),
        _ => AS_ITSELF,
    };
    let as_though = if own == AS_ITSELF && !static_rules::may_spend_as_though(cx, &spenders) { own } else { static_rules::spend_as_though(cx, &spenders, &asked, own) };
    // The permission a spell is being cast by may say it of colorless mana or of mana from a snow source, for that spell and its
    // caster alone.
    let by_cast = cx.g.casting.filter(|c| !gone && c.player == player && c.spell == source).map_or(AnyColorFrom::default(), |c| c.any_color_from);
    spending(cx, player, source, helpers.purpose, any, static_rules::as_any_color(as_though, by_cast))
}

/// `uncovered`, where `how` lets the payer spend some mana as though it were another type (CR 609.4b): as a flow. `owed` is the
/// cost as the payment views it (`Spending::view`), `how` what matches the pool to it (`Spending::viewed`).
pub(super) fn uncovered_as(pool: &ManaPool, owed: &ManaCost, how: &Spending) -> ManaCost {
    if !how.by_flow() { uncovered(pool, owed) } else { quality_uncovered(&pool_groups(pool), owed, how) }
}

/// What of `due` the pool of `player` does not cover now, `how` what they may spend and on what (its view of the cost already in `due`):
/// matched as a flow where the kinds of mana there tell more than their types (CR 107.4h, 609.4b, 106.6).
pub(super) fn uncovered_now(cx: &Cx, player: PlayerId, how: &Spending, due: &ManaCost) -> ManaCost {
    if due.snow > 0 || how.tells_apart() || how.by_source() || how.reads_snow() {
        quality_uncovered(&quality_groups(cx, player, how, &[]), due, &how.viewed())
    } else {
        uncovered_as(&spendable(cx, player, how), due, &how.viewed())
    }
}

/// Whether `after`, what more mana leaves uncovered, is less than `before`: another cost, or where `how` lets mana be spent as
/// though it were another type (found as a flow whose leftover symbols may fall differently), less of it.
pub(super) fn uncovered_helps(after: &ManaCost, before: &ManaCost, how: &Spending) -> bool {
    if !how.by_flow() { after != before } else { after.mana_value() < before.mana_value() }
}

/// Pays the mana of a cost (CR 601.2h), its mana abilities' window past (CR 601.2g): silently when the pool pays it in exactly one
/// way and nothing else could pay any of it, otherwise by asking, with the pool's mana and whatever else may pay (convoke's
/// creatures, delve's cards, improvise's artifacts) offered, until nothing is owed. What was spent, and what that does to what it
/// paid for (`ManaRestriction::effects`, CR 106.6). `checkpoint` lets the cost's other parts be paid between units.
///
/// How its Phyrexian symbols are paid, and those a static ability lets be paid with life, was announced before that window, or,
/// paid as something resolves, just before this (CR 601.2b, 118.13b). The life of the first is a part of the cost of its own; that
/// of the second (`Helpers::symbol_life`) is paid here.
pub(crate) fn pay_mana_used(cx: &mut Cx, player: PlayerId, source: ObjectId, mut total: ManaCost, helpers: &Helpers, scope: PaymentScope, mut checkpoint: Option<&mut dyn FnMut(&mut Cx, &mut PaidForMana) -> R<bool>>) -> R<(ManaPool, u32)> {
    debug_assert!((helpers.abilities_closed || total.is_zero()) && !total.has_phyrexian());
    // A monocolored hybrid symbol not yet announced (a cost changed after the announcement, or paid a number of times) is announced
    // now, as the cost is paid (CR 118.13b).
    if total.twobrid != [0; 5] {
        announce_twobrids_for(cx, player, source, &mut total, helpers.any, Some(helpers.purpose), None)?;
    }
    // CR 609.4b: a player who may spend mana as though it were mana of any color for this cost pays each colored symbol with
    // any mana, and one who may spend mana of any type on it every symbol; the cost is not changed, nor is what was spent.
    // What is owed keeps the cost's symbols, since what pays instead of mana pays only some of them (delve and improvise
    // generic mana, convoke a symbol of its creature's color, CR 702.66a, 702.126a, 702.51a); the mana is asked for as the
    // payment's view of what is left. It is read as each unit is spent (`spend_any_now`): after the mana abilities' window,
    // and again after anything else is done between units - another part of the cost paid (`checkpoint_mana`), a permanent
    // tapped to pay - which alone could change it (`read_any`); spending the pool's mana does not.
    // With it, what each type may be spent as though it were (CR 609.4b, `static_rules::spend_as_though`): none but while such
    // an ability is in force, when the pool's mana is offered and paid as a flow (`Spending::spends_as_though`), a unit the
    // payer chooses to spend as though it were another type paying as that type (`ActionOption::spend_as`). Both are the
    // payment's `Spending`, as last read.
    let mut read = Spending::PLAIN;
    let mut read_any = true;
    // The mana spent while each reading of it held (by `AnyMana`), with how much of each type came from snow sources: what
    // a unit could pay is what it could as it was spent, for whether the payment needed a rule for one spell
    // (`use_up_mana_cost_spend_rule`). `credited`, how much of `paid` and `snow_spent` is already counted there. Mana spent
    // while some type could be spent as though it were another is counted apart, with what each type could stand for then.
    let mut spent_under = [(ManaPool::default(), [0u32; 6]); 3];
    let mut spent_as_though: Vec<(AnyMana, SpentAs)> = Vec::new();
    let mut credited = [(ManaPool::default(), [0u32; 6]); 2];
    // The mana spent that can't pay generic costs (CR 106.6), with how much of it from snow sources: counted apart too, as it paid only
    // symbols (`credit_reading`).
    let mut apart_spent = (ManaPool::default(), [0u32; 6]);
    // The symbols of the spell's mana cost that a rule reaching only them lets other mana pay (CR 609.4b, 601.2f), losing
    // those it pays.
    let on_any = helpers.mana_cost_any;
    // The mana from snow sources spent, by type: what a {S} symbol was paid with (CR 107.4h), for whether the payment needed
    // a rule for one spell (`use_up_mana_cost_spend_rule`).
    let mut snow_spent = [0u32; 6];
    // What the mana spent so far may have left owed (`Way`): one way, but where a unit could have paid several symbols none of which is as
    // well left as another.
    let mut ways_left = vec![Way { owed: total, on: helpers.mana_cost, on_x: [0; 6] }];
    let mut paid = ManaPool::default();
    let mut used = 0u32;
    // What has paid instead of mana (`Helpers::for_mana`): the objects that pay a symbol of their colors (convoke's creatures,
    // by their colors), and those that pay {1} each.
    let mut convoking: Vec<ColorSet> = Vec::new();
    let mut generic_paid: u32 = 0;
    // What they took, tapped as it was chosen or set apart to be moved, carried out together when the cost is paid: delve's
    // cards are one payment (CR 702.66a, 601.2h), exiled together, so that a "one or more cards are put into exile" ability
    // triggers once (CR 603.2c); the tapping is announced together.
    let mut for_mana = PaidForMana::default();
    // How many objects each of them has taken, against the number of one that pays no more than its own (waterbend's, CR 701.67b).
    let mut took = [0u32; pay::PayParts::MOST];
    // The mana spent, unit by unit, with the source of each (CR 106.3).
    let mut taken: Vec<ManaTaken> = Vec::new();
    let record = helpers.mana_ability;
    let on_x = loop {
        // What may pay X is what the spell's text says as each unit is spent (CR 611.3a), not as X was announced: the mana
        // abilities' window, a part of the cost paid between units or a permanent tapped to pay may have changed the text.
        for way in &mut ways_left { x_mana_as_paid(cx, source, helpers, &mut way.owed); }
        x_mana_as_paid(cx, source, helpers, &mut total);
        let costs: Vec<ManaCost> = ways_left.iter().map(|way| way.left(generic_paid)).collect();
        if let Some(done) = costs.iter().position(|cost| convoked(cost, &convoking).is_zero()) {
            break ways_left[done].on_x;
        }
        if read_any {
            credit_reading(&mut spent_under, &mut spent_as_though, &mut credited, &read, &paid, &snow_spent, &apart_spent);
            read = spend_any_now(cx, player, source, helpers);
            read_any = false;
        }
        // How the mana may be spent, what it pays for as it is now; and, matched to the cost as it views it (`due`), with mana
        // of any color or type paid as generic there.
        let how = read.for_payment(payment_now(cx, player, source, helpers.purpose));
        let viewed = how.viewed();
        let any = how.any();
        let pool = if helpers.no_mana { ManaPool::default() } else { spendable(cx, player, &how) };
        let x_restricted = costs.iter().any(|cost| cost.x_part() > 0);
        let by_flow = how.by_flow() || costs.iter().any(|cost| cost.snow > 0);
        // What the mana spent and the creatures tapped for convoke leave: whichever symbols, or {1}, each pays is the payer's choice (CR
        // 702.51a), made by what the rest of the mana pays. One way for most payments.
        // The mana asked for in each of those ways, one the pool pays as it is first: the question's (`remaining`).
        // With the place of the way it is of (`ways_left`).
        let mut dues: Vec<(ManaCost, usize)> = Vec::new();
        for (at, (way, cost)) in ways_left.iter().zip(&costs).enumerate() {
            let lefts = if convoking.is_empty() { vec![*cost] } else { convoked_ways(cost, &convoking, how.tells_apart() || x_restricted) };
            dues.extend(lefts.iter().map(|left| (as_paid_on(any, on_any, &way.on, left), at)));
        }
        if dues.len() > 1 {
            let mut seen = std::collections::HashSet::new();
            dues.retain(|&(due, _)| seen.insert(due));
        }
        // The pool in groups no source tells apart, where a way is judged by them.
        let untold = if !helpers.no_mana && by_flow && dues.len() > 1 { quality_groups(cx, player, &how, &[]) } else { Vec::new() };
        let covers = |due: &ManaCost| if by_flow { quality_plan(&untold, due, &viewed).is_some() } else { !matches!(ways(&pool, due), Ways::None) };
        if dues.len() > 1 { dues.sort_by_cached_key(|(due, _)| !covers(due)); }
        // What was spent, and has paid instead of mana, pays something each in no way: nothing offered leads here.
        let Some(&(due, due_way)) = dues.first() else { return Err(Stop::Cancel) };
        // The others the pool pays as it is: it pays the cost one way only where it pays each of them so.
        let also: Vec<(ManaCost, usize)> = dues[1..].iter().copied().take_while(|(due, _)| covers(due)).collect();
        let candidates = if helpers.any() { pay_candidates(cx, player, source, helpers, scope, &costs, &convoking, &for_mana, &took) } else { Vec::new() };
        let mut decided = ways(&pool, &due);
        if let Ways::One(spent) = decided
            && also.iter().any(|(due, _)| !matches!(ways(&pool, due), Ways::One(other) if other == spent))
        {
            decided = Ways::Many;
        }
        // Every unit that could be spent on this is, as itself and from no snow source, and nothing else could pay instead:
        // there is nothing to choose, so nothing is told apart.
        let all_spent = candidates.is_empty() && !x_restricted && !how.by_flow() && due.snow == 0
            && matches!(decided, Ways::One(spent) if spent == pool.0) && !cx.s().mana_from_of(player).any(|m| m.snow());
        // Mana a rule tells apart by its source (CR 106.3), by the source that produced it.
        let told = if helpers.no_mana || all_spent { Vec::new() } else { static_rules::mana_told_apart(cx.s(), cx.cards(), player, source) };
        let told_mana = told_pools(cx, player, &told);
        // Mana that may be spent as though it were another type is paid as a flow too (`Spending::spends_as_though`), and so is
        // restricted mana (CR 106.6) told apart by its source, each restriction's mana from each source a group of its own, and mana
        // that can't pay generic costs.
        let qualified = due.snow > 0 || how.by_flow()
            || cx.s().mana_from_of(player).any(|m| m.snow() || m.restriction.is_some() && told.iter().any(|p| p.holds(m)));
        let groups = if qualified && !helpers.no_mana { Some(quality_groups(cx, player, &how, &told)) } else { None };
        // Which mana pays X's part, where only some mana may (CR 107.3, 601.2h), is the payer's choice as much as which pays
        // the rest: the pool pays the cost one way only where it pays X's part one way. Mana spent as though it were another
        // type pays X as its own type still (CR 609.4b), so a payment that may spend it so has no one way of paying X's part.
        // With what has paid X's part so far: the mana of each type spent on it in all, the same in each way the pool pays.
        let x_one_way = |pays: &dyn Fn(&ManaCost) -> bool| {
            let so_far = ways_left[due_way].on_x;
            if !x_restricted { return Some(so_far) }
            if any != AnyMana::No || how.by_flow() || on_any != AnyMana::No && helpers.mana_cost.x > 0 { return None }
            let on_x = |due: &ManaCost, at: usize| x_paid_one_way(due, pays).map(|x| std::array::from_fn(|m| ways_left[at].on_x[m] + x[m]));
            let one: [u32; 6] = on_x(&due, due_way)?;
            also.iter().all(|(due, at)| on_x(due, *at) == Some(one)).then_some(one)
        };
        if let Some(groups) = &groups {
            decided = Ways::Many;
            if let Some((plan, true)) = quality_plan(groups, &due, &viewed).filter(|_| candidates.is_empty() && checkpoint.is_none())
                && also.iter().all(|(due, _)| matches!(quality_plan(groups, due, &viewed), Some((other, true)) if other == plan))
                && let Some(x) = x_one_way(&|shape| quality_plan(groups, shape, &viewed).is_some())
            {
                for (group, n) in groups.iter().copied().zip(plan) {
                    if n == 0 { continue; }
                    if take_group(cx, player, group, n, &told, &mut taken, record) != n { return Err(Stop::Cancel); }
                    paid.0[group.mana as usize] += n;
                    if group.snow { snow_spent[group.mana as usize] += n; }
                    if group.judged().is_some() { note_apart(&mut apart_spent, &group, n); }
                    if let Some(r) = group.restriction { used = mana_effects_with(used, spent_effects(cx, player, source, helpers.purpose, r), n); }
                }
                break x;
            }
        }
        // Ordinary mana and restricted mana of a kind are different units (CR 106.6): spending only some of that kind
        // is the player's choice, even when the pool pays the cost one way. So is spending only some of the mana of a kind
        // that came from sources a rule tells apart (CR 106.3, 601.2h).
        if let Ways::One(spent) = decided
            && !told.is_empty()
        {
            let plain = cx.s().player(player).pool;
            let split = Mana::ALL.iter().any(|&m| {
                let apart: u32 = told_mana.iter().map(|(_, p)| p.get(m)).sum();
                let groups = told_mana.iter().filter(|(_, p)| p.get(m) > 0).count() + usize::from(plain.get(m) > apart);
                groups > 1 && spent[m as usize] > 0 && spent[m as usize] < pool.get(m)
            });
            if split {
                decided = Ways::Many;
            }
        }
        if let Ways::One(spent) = decided {
            let plain = cx.s().player(player).pool;
            let restricted = restricted_for(cx, player, &how);
            let choice = Mana::ALL.iter().any(|&m| {
                let apart: u32 = told_mana.iter().map(|(_, p)| p.get(m)).sum();
                let kinds = restricted.iter().filter(|(_, p)| p.get(m) > 0).count()
                    + told_mana.iter().filter(|(_, p)| p.get(m) > 0).count()
                    + usize::from(plain.get(m) > apart);
                kinds > 1 && spent[m as usize] > 0 && spent[m as usize] < pool.get(m)
            });
            if choice {
                decided = Ways::Many;
            }
        }
        let x_paid = if matches!(decided, Ways::One(_)) { x_one_way(&|shape| !matches!(ways(&pool, shape), Ways::None)) } else { None };
        if matches!(decided, Ways::One(_)) && x_paid.is_none() {
            decided = Ways::Many;
        }
        let spend_pool = |cx: &mut Cx, paid: &mut ManaPool, used: &mut u32, taken: &mut Vec<ManaTaken>, spent: [u32; 6]| {
            *used = mana_effects_with(*used, take_mana(cx, player, source, helpers.purpose, &how, &spent, taken, record), 1);
            for mana in Mana::ALL {
                paid.0[mana as usize] += spent[mana as usize];
            }
        };
        if let Ways::One(spent) = decided
            && candidates.is_empty()
        {
            if checkpoint.is_none() {
                spend_pool(cx, &mut paid, &mut used, &mut taken, spent);
                break x_paid.unwrap_or_default();
            }
            let Some(mana) = Mana::ALL.into_iter().find(|m| spent[*m as usize] > 0) else { break ways_left[due_way].on_x };
            let mut one = [0; 6];
            one[mana as usize] = 1;
            spend_pool(cx, &mut paid, &mut used, &mut taken, one);
            spend_unit(&mut ways_left, &how, on_any, &Unit::plain(mana), generic_paid, &convoking);
            if owes(&ways_left, generic_paid, &convoking) {
                read_any |= checkpoint_mana(cx, player, source, helpers.purpose, &mut taken, &mut for_mana, &mut checkpoint)?;
            }
            continue;
        }
        let mut options = Vec::new();
        if matches!(decided, Ways::One(_)) && checkpoint.is_none() {
            // The pool's one way of paying, which the player may take or pay some other way instead.
            options.push(ActionOption::simple(ActionKind::ConfirmCasting));
        } else if !helpers.no_mana {
            let restricted = restricted_for(cx, player, &how);
            for (due, _) in &dues {
                let more = match &groups {
                    Some(groups) => quality_assign_options(groups, due, &viewed),
                    None => assign_options(&cx.s().player(player).pool, &restricted, &told_mana, due, &viewed),
                };
                if options.is_empty() { options = more; } else { for option in more { if !options.contains(&option) { options.push(option); } } }
            }
        }
        // Which part each object offered is for: its place among them.
        let offered: Vec<(ActionKind, Option<ObjectId>, u8, usize)> = candidates.iter().map(|c| (c.option.kind, c.option.source, c.option.index, c.place)).collect();
        options.extend(candidates.into_iter().map(|c| c.option));
        // An action whose payment has made hidden information known is not given up (`takeback::may_take_back`) - but for
        // a payment left with no other way on, which can't be completed and so is taken back (CR 601.2h, 734.1).
        if helpers.assist != AssistStep::HelperPays && (crate::takeback::may_take_back(cx.g) || options.is_empty()) {
            options.push(ActionOption::simple(ActionKind::CancelCasting));
        }
        let shown = if helpers.any() {
            let mut t = total;
            t.generic = t.generic.saturating_sub(generic_paid);
            convoked(&t, &convoking)
        } else {
            total
        };
        let ask = RequestKind::PayCosts { source, total: shown, remaining: due, options, mana_abilities: false, announcing: false, x: 0, most: 0, least: 0, loyalty: false, attackers: helpers.attackers.to_vec(), blockers: helpers.blockers_asked(), life: helpers.life, governs: "", assist: helpers.assist, x_cost: None };
        // The player assisting pays for a spell that is not theirs to take back (CR 702.132a).
        let Some(answer) = cx.ask_paying(player, ask, helpers.assist != AssistStep::HelperPays)? else {
            read_any = true;
            continue;
        };
        match answer {
            Answer::Act(action) => match action.kind {
                ActionKind::AssignMana => {
                    let mana = action.mana.expect("mana");
                    if groups.is_some() {
                        let from = named_part(&told, action.source, action.rider, action.kinds);
                        let group = ManaGroup { mana, snow: action.snow, restriction: action.restriction, from, n: 1 };
                        if take_group(cx, player, group, 1, &told, &mut taken, record) != 1 { return Err(Stop::Cancel); }
                        if let Some(r) = action.restriction { used = mana_effects_with(used, spent_effects(cx, player, source, helpers.purpose, r), 1); }
                        paid.0[mana as usize] += 1;
                        if action.snow { snow_spent[mana as usize] += 1; }
                        if group.judged().is_some() { note_apart(&mut apart_spent, &group, 1); }
                        // Which symbol it pays - the generic mana too, where some of the pool can't pay generic costs (CR 106.6) - is no
                        // choice the payer is asked: every way that may matter is kept. Spent as though it were another type (CR 609.4b), it
                        // is still its own: spent on X as its own (`Event::SpentOnX`).
                        let unit = Unit { mana, lead: action.spend_as.unwrap_or(mana), snow: action.snow, pay_snow: action.pay_snow, apart: group.judged().is_some() };
                        spend_unit(&mut ways_left, &how, on_any, &unit, generic_paid, &convoking);
                        if owes(&ways_left, generic_paid, &convoking) {
                            read_any |= checkpoint_mana(cx, player, source, helpers.purpose, &mut taken, &mut for_mana, &mut checkpoint)?;
                        }
                        continue;
                    }
                    match action.restriction {
                        // Only mana of a restriction that may pay for this (CR 106.6): `validate` holds the answer
                        // to the options, which offer no other.
                        Some(r) => {
                            used = mana_effects_with(used, spent_effects(cx, player, source, helpers.purpose, r), 1);
                            crate::takeback::spend(cx, player, Some(r), mana, 1, cantrip_state::ManaPick::Any, &mut taken, record);
                        }
                        // Mana of the source the option names, or of none a rule tells apart (CR 106.3).
                        None => {
                            let pick = match named_part(&told, action.source, action.rider, action.kinds) {
                                Some(part) => cantrip_state::ManaPick::From(part),
                                None => cantrip_state::ManaPick::Except(&told),
                            };
                            crate::takeback::spend(cx, player, None, mana, 1, pick, &mut taken, record);
                        }
                    }
                    paid.0[mana as usize] += 1;
                    spend_unit(&mut ways_left, &how, on_any, &Unit::plain(mana), generic_paid, &convoking);
                    if owes(&ways_left, generic_paid, &convoking) {
                        read_any |= checkpoint_mana(cx, player, source, helpers.purpose, &mut taken, &mut for_mana, &mut checkpoint)?;
                    }
                }
                ActionKind::ConfirmCasting => {
                    let Ways::One(spent) = decided else { return Err(Stop::Cancel) };
                    spend_pool(cx, &mut paid, &mut used, &mut taken, spent);
                    break x_paid.unwrap_or_default();
                }
                ActionKind::TapToPay | ActionKind::ExileToPay => {
                    let id = action.source.expect("source");
                    let Some(&(.., place)) = offered.iter().find(|&&(kind, source, index, _)| kind == action.kind && source == Some(id) && index == action.index) else {
                        return Err(Stop::Cancel);
                    };
                    let Some(part) = helpers.for_mana.iter().nth(place) else { return Err(Stop::Cancel) };
                    let Some(pays) = part.rule.for_mana else { return Err(Stop::Cancel) };
                    let colors = cx.chars(id).colors;
                    if part.rule.does.act == pay::Act::Tap {
                        // The creatures and artifacts tapped to pay are tapped as the cost is paid, all at once (CR 601.2h): their
                        // events are announced together when it is (CR 603.2c).
                        if ops::tap_quietly(cx, id) {
                            read_any = true;
                            for_mana.tapped.push(Event::Tapped { permanent: id, player });
                            for_mana.receipts.push((id, place));
                        }
                    } else {
                        for_mana.moving.push((id, place));
                    }
                    took[place] += 1;
                    if pays.colors { convoking.push(colors) } else { generic_paid += 1 }
                    // What it says of each it takes, for the history: a creature tapped for convoke convoked the spell (CR 702.51c).
                    let paying = scope.paying(source, player, &part, &[]);
                    for event in (part.rule.reports)(&paying, &[id]) {
                        cx.record(event);
                    }
                    ways_left.retain(|way| way.holds(generic_paid, &convoking));
                    if owes(&ways_left, generic_paid, &convoking) {
                        read_any |= checkpoint_mana(cx, player, source, helpers.purpose, &mut taken, &mut for_mana, &mut checkpoint)?;
                    }
                }
                _ => return Err(Stop::Cancel),
            },
            _ => return Err(Stop::Cancel),
        }
    };
    // The life of the symbols paid with life rather than their mana (CR 601.2h, `SymbolLifePaid`), paid with it only while the
    // static abilities that let it still do, for this payer, as much: one whose source was sacrificed for mana in the window,
    // or another part of the cost paid first took away (CR 601.2g-h), leaves them owed as mana, and the payment is given up.
    let symbol = helpers.symbol_life;
    if symbol.life > 0 && static_rules::symbol_life(cx, player).life_of(&symbol.symbols) != Some(symbol.life) {
        return Err(Stop::Cancel);
    }
    // A mana ability that cost life while paying (Mana Confluence) may have left too little, which gives the whole payment up.
    if !rest_payable(cx, player, 0, symbol.life, symbol.paid) {
        return Err(Stop::Cancel);
    }
    if symbol.life > 0 {
        ops::pay_life(cx, player, life_paid(symbol.life));
    }
    if !taken.is_empty() {
        let cast = helpers.purpose.casting() && cx.s().obj(source).zone.is(ZoneKind::Stack);
        record_spent(cx, player, source, cast, &taken);
    }
    // A rule for paying a mana cost that is for one spell (CR 611.2a) is used up by the spell whose payment needed it.
    if on_any != AnyMana::No && any_type_part(&helpers.mana_cost) {
        credit_reading(&mut spent_under, &mut spent_as_though, &mut credited, &read, &paid, &snow_spent, &apart_spent);
        use_up_mana_cost_spend_rule(cx, player, source, read.any(), &spent_under, &spent_as_though, &helpers.mana_cost, &total, &convoking, generic_paid);
    }
    if on_x != [0; 6] {
        let cast = helpers.purpose.casting() && cx.s().obj(source).zone.is(ZoneKind::Stack);
        for mana in Mana::ALL.into_iter().filter(|&m| on_x[m as usize] > 0) {
            cx.record(Event::SpentOnX { player, on: source, cast, mana, n: on_x[mana as usize] });
        }
    }
    commit_for_mana(cx, player, source, scope, &helpers.for_mana, &mut for_mana)?;
    Ok((paid, used))
}

/// Counts the mana `paid` (and `snow` of it) that `credited` does not yet count as spent under the reading `under` holds
/// (`pay_mana_used`'s `spent_under`).
fn credit_spent(under: &mut (ManaPool, [u32; 6]), credited: &mut (ManaPool, [u32; 6]), paid: &ManaPool, snow: &[u32; 6]) {
    for m in 0..6 {
        under.0.0[m] += paid.0[m] - credited.0.0[m];
        under.1[m] += snow[m] - credited.1[m];
    }
    *credited = (*paid, *snow);
}

/// `credit_spent` under the reading `read` (its `AnyMana`), or - where some type could be spent as though it were another
/// (`Spending::spends_as_though`) - apart, with what each type of it could stand for then (`paid_with`'s `wider`): every type
/// its `AnyMana` lets, and those it could be spent as though it were (CR 609.4b).
/// `apart`, how much of the mana can't pay generic costs (CR 106.6), is always counted apart. `credited`: what is counted already, of
/// the rest and of that.
#[allow(clippy::too_many_arguments)]
fn credit_reading(spent_under: &mut [(ManaPool, [u32; 6]); 3], spent_as_though: &mut Vec<(AnyMana, SpentAs)>, credited: &mut [(ManaPool, [u32; 6]); 2], read: &Spending, paid: &ManaPool, snow: &[u32; 6], apart: &(ManaPool, [u32; 6])) {
    let any = read.any();
    let wide = stands_for(any);
    let mut note = |credited: &mut (ManaPool, [u32; 6]), paid: &ManaPool, snow: &[u32; 6], apart: bool| {
        let mut under = (ManaPool::default(), [0u32; 6]);
        credit_spent(&mut under, credited, paid, snow);
        if under.0 != ManaPool::default() {
            spent_as_though.push((any, SpentAs { stood: read.as_though_of().map(|t| t | wide), paid: under.0, snow: under.1, apart }));
        }
    };
    note(&mut credited[1], &apart.0, &apart.1, true);
    let paid = &ManaPool(std::array::from_fn(|m| paid.0[m] - apart.0.0[m]));
    let snow = &std::array::from_fn(|m| snow[m] - apart.1[m]);
    if !read.spends_as_though() {
        return credit_spent(&mut spent_under[any as usize], &mut credited[0], paid, snow);
    }
    note(&mut credited[0], paid, snow, false);
}

/// Whether something is still owed (every way leaves as much).
fn owes(ways: &[Way], generic_paid: u32, convoking: &[ColorSet]) -> bool {
    !ways.iter().any(|way| convoked(&way.left(generic_paid), convoking).is_zero())
}

/// Whether `pool` pays `owed` now, however its symbols that can be paid in more than one way are paid (CR 118.13): each
/// Phyrexian symbol with its color or 2 life, a hybrid one with either color or 2 life, at most `life_room` life between
/// them (CR 107.4f), and each monocolored hybrid symbol with its color or {2} (CR 107.4e). Symbols of one kind and color are alike, so each choice is how many of them
/// are paid each way. `any`: the payer may spend mana as though it were mana of any color or type for it (CR 609.4b), so once
/// those symbols are announced each one it covers is paid with any mana (`AnyMana::view`), as `pay_mana_used` pays it.
pub(crate) fn pool_pays(pool: &ManaPool, owed: &ManaCost, life_room: i32, any: AnyMana) -> bool {
    pool_announcements_pay(owed, life_room, any, &|cost| !matches!(ways(pool, cost), Ways::None))
}

/// Whether `f` holds for `cost` with some of its symbols paid with life rather than mana as `rules` let them be (CR 601.2h,
/// `announce_symbol_life`: K'rrik's), at most `budget` life between them, the rest left as mana: each choice of how many of
/// each kind a rule reaches (a colored symbol's type, a hybrid symbol's pair) that no further symbol would fit into, since
/// paying more with life never asks more mana. `f` is given the cost left and the life the symbols take. Advice: the payment
/// asks the real choice.
pub(crate) fn symbols_paid_with_life(cost: &ManaCost, rules: &static_rules::SymbolLife, budget: u64, f: &mut dyn FnMut(&ManaCost, u64) -> bool) -> bool {
    // A monocolored hybrid symbol of a color reached ({2/B}) not yet announced: as {B}, which life may then pay, or as {2},
    // which it may not (CR 601.2b, K'rrik's ruling) - how many of them each way, since they are alike.
    if let Some(c) = (0..5).find(|&c| cost.twobrid[c] > 0 && rules.of(Color::ALL[c].mana()).is_some()) {
        let n = cost.twobrid[c];
        return (0..=n).rev().any(|k| {
            let mut next = *cost;
            next.announce_twobrids(c, k, n - k);
            symbols_paid_with_life(&next, rules, budget, f)
        });
    }
    // Each kind reached: the symbol, how many the cost has, and the life each takes.
    let mut kinds: Vec<((Mana, Mana), u32, u64)> = Vec::new();
    for m in Mana::ALL {
        if let Some(life) = rules.of(m).filter(|_| cost.symbols[m as usize] > 0) {
            kinds.push(((m, m), cost.symbols[m as usize], u64::from(life)));
        }
    }
    for (pair, n) in cost.hybrid.kinds() {
        if let Some(life) = rules.of_symbol(pair) {
            kinds.push((pair, n, u64::from(life)));
        }
    }
    if kinds.is_empty() {
        return f(cost, 0);
    }
    fn go(at: usize, rest: ManaCost, left: u64, budget: u64, kinds: &[((Mana, Mana), u32, u64)], f: &mut dyn FnMut(&ManaCost, u64) -> bool) -> bool {
        let Some(&((a, b), n, life)) = kinds.get(at) else {
            // Only a choice no further symbol fits into: one with room for another pays no more mana than this.
            let more = kinds.iter().any(|&((a, b), _, life)| life <= left && if a == b { rest.symbols[a as usize] > 0 } else { rest.hybrid.count((a, b)) > 0 });
            return !more && f(&rest, budget - left);
        };
        let most = u64::from(n).min(left / life) as u32;
        (0..=most).rev().any(|k| {
            let mut next = rest;
            if a == b { next.symbols[a as usize] -= k; } else { next.hybrid.remove_n((a, b), k); }
            go(at + 1, next, left - u64::from(k) * life, budget, kinds, f)
        })
    }
    go(0, *cost, budget, budget, &kinds, f)
}

pub(crate) fn pool_announcements_pay(owed: &ManaCost, life_room: i32, any: AnyMana, pays: &impl Fn(&ManaCost) -> bool) -> bool {
    fn go(rest: ManaCost, life_room: i32, any: AnyMana, at: usize, pays: &impl Fn(&ManaCost) -> bool) -> bool {
        if at == 10 {
            // Then each pair's hybrid Phyrexian symbols (CR 107.4f): how many are paid with 2 life, the rest with mana of
            // either color, as their two-color hybrid symbols.
            return if rest.hybrid_phyrexian == [0; 10] { pays(&any.view(&rest)) } else { go_hybrid(rest, life_room, any, 0, pays) };
        }
        let (color, phyrexian) = (at % 5, at < 5);
        let n = if phyrexian { rest.phyrexian[color] } else { rest.twobrid[color] };
        let mana = Color::ALL[color].mana() as usize;
        // `other` of them paid the other way: with 2 life, or with {2}.
        (0..=n).any(|other| {
            let mut next = rest;
            let room = if phyrexian {
                next.phyrexian[color] = 0;
                next.symbols[mana] += n - other;
                life_room - 2 * other as i32
            } else {
                next.announce_twobrids(color, n - other, other);
                life_room
            };
            room >= 0 && go(next, room, any, at + 1, pays)
        })
    }
    fn go_hybrid(rest: ManaCost, life_room: i32, any: AnyMana, pair: usize, pays: &impl Fn(&ManaCost) -> bool) -> bool {
        if pair == 10 {
            return pays(&any.view(&rest));
        }
        let n = rest.hybrid_phyrexian[pair];
        (0..=n).any(|life| {
            let mut next = rest;
            next.hybrid_phyrexian[pair] = 0;
            let room = life_room - 2 * life as i32;
            next.hybrid.add(ManaCost::hybrid_phyrexian_pair(pair), u32::from(n - life));
            room >= 0 && go_hybrid(next, room, any, pair + 1, pays)
        })
    }
    go(*owed, life_room, any, 0, pays)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What one unit of `mana` leaves of `owed` in the first way it may pay it (`unit_pays`), none where it pays nothing.
    fn spend_on(any: AnyMana, on_any: AnyMana, on: &mut ManaCost, owed: &mut ManaCost, mana: Mana) {
        if let Some(&first) = unit_pays(&Spending::new(None, any, AS_ITSELF), on_any, on, owed, &Unit::plain(mana)).first() {
            (*owed, *on) = first;
        }
    }

    fn spend_as(any: AnyMana, owed: &mut ManaCost, mana: Mana) {
        spend_on(any, AnyMana::No, &mut ManaCost::ZERO.clone(), owed, mana);
    }

    /// `cost` as a payment views it, `n` of its generic mana symbols any mana pays.
    fn viewed(cost: &str, n: u32) -> ManaCost {
        ManaCost { as_generic: AsGeneric::of(n), ..mana(cost) }
    }

    fn spent_as(stood: AsThough, paid: ManaPool, apart: bool) -> SpentAs {
        SpentAs { stood, paid, snow: [0; 6], apart }
    }

    /// Every order of picking `pool`'s units, one of those that pay something in some way at a time: whether each ends with the cost paid.
    fn every_order_pays(pool: &[Unit], ways: &[Way], how: &Spending, on_any: AnyMana, convoking: &[ColorSet]) -> bool {
        if !owes(ways, 0, convoking) {
            return true;
        }
        let mut offered = 0;
        let pays = (0..pool.len()).all(|i| {
            let unit = |u: &Unit| Unit { mana: u.mana, lead: u.lead, snow: u.snow, pay_snow: u.pay_snow, apart: u.apart };
            let mut next = ways.to_vec();
            spend_unit(&mut next, how, on_any, &pool[i], 0, convoking);
            if next.is_empty() {
                return true;
            }
            offered += 1;
            let rest: Vec<Unit> = (0..pool.len()).filter(|&j| j != i).map(|j| unit(&pool[j])).collect();
            every_order_pays(&rest, &next, how, on_any, convoking)
        });
        pays && offered > 0
    }

    fn way(owed: ManaCost, on: ManaCost) -> Vec<Way> {
        vec![Way { owed, on, on_x: [0; 6] }]
    }

    /// CR 601.2h, 107.4e, 107.4h, 107.3, 106.6, 609.4b: where the pool can pay the cost, whatever unit is picked next of those offered, the rest
    /// can still pay the rest: with hybrid symbols that share a color, {S}, X only some mana may pay, mana that can't pay generic costs, mana
    /// as though it were another type, a rule on the mana cost alone, and a creature tapped for convoke.
    #[test]
    fn no_pick_offered_leaves_a_payable_cost_unpayable() {
        use Mana::*;
        let units = |pool: &[Mana]| pool.iter().map(|&m| Unit::plain(m)).collect::<Vec<_>>();
        let all = |pool: &[Unit], owed: ManaCost, how: &Spending| every_order_pays(pool, &way(owed, ManaCost::ZERO), how, AnyMana::No, &[]);
        let plain = Spending::PLAIN;
        assert!(all(&units(&[R, R, B, W, U]), mana("{1}{B/R}{R}{R/G}"), &plain));
        assert!(all(&units(&[G, W, U, B, R]), mana("{G/W}{G/U}{B/G}{R/G}"), &plain));
        assert!(all(&units(&[W, U, U, B, C]), mana("{1}{W/U}{U/B}{U}"), &plain));
        assert!(!all(&units(&[W, W, C]), mana("{1}{W/U}{U/B}"), &plain));

        let snow = |mana, pay_snow| Unit { snow: true, pay_snow, ..Unit::plain(mana) };
        let owed = ManaCost { snow: 1, ..mana("{1}{G}") };
        assert!(all(&[snow(G, true), snow(R, false), Unit::plain(G), Unit::plain(B)], owed, &plain));

        // "Spend only black mana on X", beside a {B/R}.
        let owed = mana("{B/R}").plus_x(1, XMana::only(B));
        assert!(all(&units(&[B, R, B]), owed, &plain));
        let owed = mana("{1}{R/G}").plus_x(2, XMana::COLORED_ONE_EACH);
        assert!(all(&units(&[R, R, G, C]), owed, &plain));

        let apart = |mana| Unit { apart: true, ..Unit::plain(mana) };
        let how = plain.telling_apart(true);
        assert!(all(&[apart(R), Unit::plain(R), Unit::plain(U)], mana("{1}{R}"), &how));
        assert!(all(&[apart(R), Unit::plain(R), Unit::plain(G)], mana("{1}{R/G}"), &how));

        let mut white_as_red = AS_ITSELF;
        white_as_red[W as usize] = 1 << R as u8;
        let sunglasses = Spending::as_though(white_as_red);
        for lead in [W, R] {
            assert!(all(&[Unit { lead, ..Unit::plain(W) }, Unit::plain(R), Unit::plain(W)], mana("{R}{W}"), &sunglasses));
        }

        // Any mana pays the mana cost's {G/W}, only its own the {G/U} beside it.
        let share = mana("{G/W}");
        assert!(every_order_pays(&units(&[G, B, R]), &way(mana("{G/W}{G/U}"), share), &plain, AnyMana::Color, &[]));

        // A green-and-white creature pays the {G} or the {W}.
        let gold = ColorSet::NONE.with(Color::Green).with(Color::White);
        assert!(every_order_pays(&units(&[G, W, U]), &way(mana("{G}{W}{U}"), ManaCost::ZERO), &plain, AnyMana::No, &[gold]));
    }

    /// The ways a wide cost paid by hand is left stay few, though any unit may pay any of its symbols: at most one for each number of each
    /// kind of symbol that many units could have paid (CR 601.2h).
    #[test]
    fn the_ways_a_wide_cost_is_left_are_each_kept_once() {
        let most = |cost: &str, how: Spending, unit: Mana, units: usize| {
            let mut ways = way(mana(cost), ManaCost::ZERO);
            (0..units).map(|_| { spend_unit(&mut ways, &how, AnyMana::No, &Unit::plain(unit), 0, &[]); ways.len() }).max()
        };
        assert_eq!(most("{W}{W}{U}{U}{B}{B}{R}{R}{G}{G}", Spending::new(None, AnyMana::Color, AS_ITSELF), Mana::R, 10), Some(51));
        assert_eq!(most("{G/W}{G/U}{B/G}{R/G}", Spending::PLAIN, Mana::G, 4), Some(6));
        assert_eq!(most("{W}{W}{W}{W}{W}", Spending::PLAIN, Mana::W, 5), Some(1));
    }

    /// A cost with no hybrid symbol paid with ordinary mana is left one way by each unit (CR 601.2h), and which of X's part a unit paid is
    /// counted by its own type (CR 107.3).
    #[test]
    fn a_unit_leaves_one_way_where_no_other_matters() {
        let one = |owed: &str, m: Mana| unit_pays(&Spending::PLAIN, AnyMana::No, &ManaCost::ZERO, &mana(owed), &Unit::plain(m));
        assert_eq!(one("{2}{R}{G}", Mana::R), [(mana("{2}{G}"), ManaCost::ZERO)]);
        assert_eq!(one("{2}{R}{G}", Mana::U), [(mana("{1}{R}{G}"), ManaCost::ZERO)]);
        assert_eq!(one("{1}{R}{R/G}", Mana::R), [(mana("{1}{R/G}"), ManaCost::ZERO)]);
        assert_eq!(one("{R}", Mana::U), []);
        assert_eq!(one("{1}{B/R}{R/G}", Mana::R).len(), 2);
        let mut ways = way(mana("{B}").plus_x(2, XMana::only(Mana::B)), ManaCost::ZERO);
        for left in [2, 1, 0] {
            spend_unit(&mut ways, &Spending::PLAIN, AnyMana::No, &Unit::plain(Mana::B), 0, &[]);
            assert!(ways.iter().all(|w| w.owed.mana_value() == left));
        }
        assert_eq!(ways[0].on_x, [0, 0, 2, 0, 0, 0]);
    }

    /// Two hybrid symbols {G/W}{G/U} are covered by {G}{W} (CR 107.4e), the {W} paying the first, and can't be paid with {G} and {R}.
    #[test]
    fn hybrid_symbols_are_covered_by_the_halves_that_cover_the_most() {
        let pool = |w, r, g| ManaPool([w, 0, 0, r, g, 0]);
        let cost = mana("{G/W}{G/U}");
        assert_eq!(uncovered(&pool(1, 0, 1), &cost), ManaCost::ZERO);
        assert_eq!(uncovered(&pool(0, 1, 1), &cost).mana_value(), 1);
        assert!(matches!(ways(&pool(1, 0, 1), &cost), Ways::Many));
        assert!(matches!(ways(&pool(2, 0, 1), &mana("{G/W}{G/U}{G/U}")), Ways::None));
    }

    /// Two creatures, green and white and white, tapped for {W}{G}{U} leave the {U} alone (CR 702.51a): the one that could pay either pays the
    /// {G}, for the other could pay nothing else.
    #[test]
    fn creatures_that_convoked_leave_no_way_in_which_one_paid_nothing() {
        let white = ColorSet::NONE.with(Color::White);
        assert_eq!(convoked_ways(&mana("{W}{G}{U}"), &[white.with(Color::Green), white], false), [mana("{U}")]);
    }

    /// CR 106.6, 107.4b, 702.51a: the pool's mana that can't pay generic costs pays the symbols, an ordinary unit then the generic mana it
    /// can't; what is left is what neither pays, a symbol any mana pays told from the generic mana. A creature tapped for convoke pays {1}
    /// where that is what the mana can't. A payment with it could have been made without a rule only as it could be spent.
    #[test]
    fn mana_that_cant_pay_generic_costs_is_matched_to_symbols() {
        let group = |mana, restriction| ManaGroup { mana, snow: false, restriction, from: None, n: 1 };
        let apart = Some(ManaRestriction::NotGeneric);
        let how = Spending::of(Some(ManaPayment::OTHER)).telling_apart(true);
        let reds = [group(Mana::R, None), group(Mana::R, apart)];
        assert_eq!(quality_plan(&reds, &mana("{1}{R}"), &how), Some((vec![1, 1], true)));
        assert!(quality_plan(&reds, &mana("{2}"), &how).is_none() && quality_plan(&reds, &mana("{R}{R}"), &how).is_some());
        assert_eq!(quality_uncovered(&reds, &mana("{2}"), &how), mana("{1}"));
        assert_eq!(quality_uncovered(&reds, &mana("{3}{R}"), &how), mana("{2}"));
        let view = AnyMana::Type.view(&mana("{1}{U}{C}"));
        let left = quality_uncovered(&reds[1..], &view, &how);
        assert_eq!((left.generic, left.any_symbols()), (2, 1));
        assert_eq!(quality_uncovered(&reds, &view, &how).mana_value(), 1);

        let white = ColorSet::of(Color::White);
        assert_eq!(convoked(&mana("{1}{W}"), &[white]), mana("{1}"));
        assert_eq!(convoked_ways(&mana("{1}{W}"), &[white], true), [mana("{1}"), mana("{W}")]);
        assert_eq!(convoked_ways(&mana("{1}{W}"), &[white], false), [mana("{1}")]);
        assert!(!convoked_ways(&mana("{2}{W}"), &[white], true).contains(&mana("{W}")));
        let gold = ColorSet(white.0 | ColorSet::of(Color::Green).0);
        for left in ["{W}", "{G}", "{G/U}"] {
            let cost = mana(left).plus(&mana(if left == "{W}" { "{G}" } else { "{W}" }));
            assert!(convoked_ways(&cost, &[gold], false).contains(&mana(left)), "{left}");
        }

        let red = ManaPool([0, 0, 0, 1, 0, 0]);
        let none = ManaPool::default();
        let with = |cost: &str| paid_with(AnyMana::No, AnyMana::No, &ManaCost::ZERO, &mana(cost), &none, &[0; 6], &[spent_as(AS_ITSELF, red, true)], &[], 0);
        assert!(with("{R}") && !with("{1}") && !with("{U}"));
        assert!(paid_with(AnyMana::No, AnyMana::Type, &mana("{U}"), &mana("{U}"), &none, &[0; 6], &[spent_as(AS_ITSELF, red, true)], &[], 0));
    }

    /// CR 702.51a: many creatures of every color leave each way of paying a wide cost once, at most one for each number of each kind of
    /// symbol they could have paid.
    #[test]
    fn the_ways_many_creatures_convoke_are_each_told_once() {
        let all = ColorSet(Color::ALL.iter().fold(0, |c, &color| c | ColorSet::of(color).0));
        let cost = mana("{10}{W}{W}{W}{U}{U}{U}{B}{B}{B}{R}{R}{R}{G}{G}{G}");
        for apart in [false, true] {
            let ways = convoked_ways(&cost, &[all; 12], apart);
            assert!(ways.len() <= 4usize.pow(5), "{}", ways.len());
            assert_eq!(ways.iter().collect::<std::collections::HashSet<_>>().len(), ways.len());
            assert!(ways.iter().all(|left| left.mana_value() == cost.mana_value() - 12));
        }
        assert!(convoked_ways(&cost, &[all; 12], true).contains(&mana("{W}{W}{W}{U}{U}{U}{B}{B}{B}{R}{R}{R}{G}")));
    }

    /// CR 107.3, 601.2h, 106.6: X that only black mana may pay is no generic mana any other unit pays, where some of the mana can't pay
    /// generic costs either: that mana pays the {B}, the ordinary black X.
    #[test]
    fn x_only_black_mana_pays_is_paid_by_it_beside_mana_that_cant_pay_generic_costs() {
        let group = |mana, restriction| ManaGroup { mana, snow: false, restriction, from: None, n: 1 };
        let apart = Some(ManaRestriction::NotGeneric);
        let how = Spending::of(Some(ManaPayment::OTHER)).telling_apart(true);
        let owed = |x_mana| ManaCost { generic: 2, not_x: 1, x_mana, ..mana("{B}") };
        let black = owed(XMana::only(Mana::B));
        assert_eq!(black.x_part(), 1);
        let pool = [group(Mana::B, None), group(Mana::R, None), group(Mana::B, apart)];
        assert_eq!(quality_plan(&pool, &black, &how), Some((vec![1, 1, 1], true)));
        let without = [group(Mana::R, None), group(Mana::R, None), group(Mana::B, apart)];
        assert!(quality_plan(&without, &black, &how).is_none());
        let left = quality_uncovered(&without, &black, &how);
        assert_eq!((left.mana_value(), left.x_part()), (1, 1));
        assert!(quality_plan(&without, &ManaCost { generic: 2, ..mana("{B}") }, &how).is_some());
        let each = ManaCost { x_mana: XMana::COLORED_ONE_EACH, not_x: 0, ..mana("{2}") };
        let reds = [group(Mana::R, None), group(Mana::R, None)];
        assert!(quality_plan(&reds, &each, &how).is_none());
        assert_eq!(quality_uncovered(&reds, &each, &how).mana_value(), 1);
        assert!(quality_plan(&pool[..2], &each, &how).is_some());
    }

    use crate::cast::ways::tests::{BEAR, cx, EXILER, ME, table, THEM};

    /// "Spend this mana only to cast your commander" (Queen's Diamond, CR 106.6): your commander is a commander you own (CR
    /// 903.3d). A commander exiled and cast by a player who does not own it - here through a permission to cast cards in exile -
    /// is not that player's commander: their {G}{G} so restricted neither has it offered nor says it may pay for it, where the
    /// owner's does both.
    #[test]
    fn mana_for_your_commander_pays_for_a_commander_you_own_and_not_another_players() {
        for owner in [ME, THEM] {
            let (mut game, ids) = table(&[(&EXILER, Zone::BATTLEFIELD, ME), (&BEAR, Zone::exile(owner), owner)]);
            let bear = ids[1];
            game.state.update_obj(bear, |obj| obj.commander = true);
            game.state.add_mana(ME, Mana::G, 2, ids[0], Some(ManaRestriction::YourCommander), ManaLasts::Step, false);
            let mut cx = cx(&mut game);
            let offered = crate::actions::payable_options(&mut cx, ME).iter().any(|o| o.kind == ActionKind::CastSpell && o.source == Some(bear));
            assert_eq!(offered, owner == ME, "the cast is offered for the restricted mana only to the commander's owner ({owner:?})");
            let ManaPayment::Spell { commander, .. } = spell_payment(&cx, ME, bear, SpellReads::NONE, CostSymbols::NONE) else { panic!("a spell's payment") };
            assert_eq!(commander, owner == ME, "the spell is the payer's commander only if the payer owns it ({owner:?})");
        }
    }

    /// "Spend this mana only to cast spells you don't own" (Thieving Varmint, CR 106.6, 108.3): cards in exile a player may cast are
    /// offered for the {G}{G} so restricted only where another player owns them.
    #[test]
    fn mana_for_spells_you_dont_own_pays_for_another_players_card_alone() {
        for owner in [ME, THEM] {
            let (mut game, ids) = table(&[(&EXILER, Zone::BATTLEFIELD, ME), (&BEAR, Zone::exile(owner), owner)]);
            let bear = ids[1];
            game.state.add_mana(ME, Mana::G, 2, ids[0], Some(ManaRestriction::SpellsYouDontOwn), ManaLasts::Step, false);
            let mut cx = cx(&mut game);
            let offered = crate::actions::payable_options(&mut cx, ME).iter().any(|o| o.kind == ActionKind::CastSpell && o.source == Some(bear));
            assert_eq!(offered, owner == THEM, "{owner:?}");
        }
    }

    #[test]
    fn mana_of_any_type_pays_a_symbol_before_the_generic_mana() {
        // CR 609.4b: mana of any type pays {1}{U}{C} as {3}, and a unit pays its own symbol, then another, the generic
        // last, which is left for delve or improvise (CR 702.66a, 702.126a).
        let mut owed = mana("{1}{U}{C}");
        assert_eq!(AnyMana::Type.view(&owed), viewed("{3}", 2));
        spend_as(AnyMana::Type, &mut owed, Mana::C);
        assert_eq!(owed, mana("{1}{U}"));
        spend_as(AnyMana::Type, &mut owed, Mana::R);
        assert_eq!(owed, mana("{1}"));
        // A unit of another type pays {C} itself, which as though of any color it does not.
        let mut owed = mana("{C}");
        spend_as(AnyMana::Type, &mut owed, Mana::R);
        assert_eq!(owed, ManaCost::ZERO);
        let mut owed = mana("{C}");
        spend_as(AnyMana::Color, &mut owed, Mana::R);
        assert_eq!(owed, mana("{C}"));
        // As though of any color, mana pays no {C} (Mycosynth Lattice's ruling): red pays the {U} and then the generic.
        let mut owed = mana("{1}{U}{C}");
        assert_eq!(AnyMana::Color.view(&owed), viewed("{2}{C}", 1));
        spend_as(AnyMana::Color, &mut owed, Mana::R);
        spend_as(AnyMana::Color, &mut owed, Mana::R);
        assert_eq!(owed, mana("{C}"));
    }

    #[test]
    fn a_rule_on_the_mana_cost_reaches_its_share_of_the_total_alone() {
        // CR 609.4b, 601.2f: Muck Rats' {B} under Derelor's {B} more is {B}{B}, of which one {B} is the mana cost's; mana of
        // any type pays that one, and the increase is still paid with black.
        let (share, total) = (mana("{B}"), mana("{B}{B}"));
        assert_eq!(as_paid_on(AnyMana::No, AnyMana::Type, &share, &total), viewed("{1}{B}", 1));
        // {C} is a type and no color (CR 106.1b): any type pays it, as though of any color it does not.
        assert_eq!(as_paid_on(AnyMana::No, AnyMana::Type, &mana("{C}"), &mana("{1}{C}")), viewed("{2}", 1));
        assert_eq!(as_paid_on(AnyMana::No, AnyMana::Color, &mana("{C}"), &mana("{1}{C}")), mana("{1}{C}"));
        // A share the total no longer has (a reduction took it, Morophon's ruling) is no part of it.
        assert_eq!(as_paid_on(AnyMana::No, AnyMana::Type, &mana("{G}{G}"), &mana("{G}")), viewed("{1}", 1));
        // No rule: the total as it is.
        assert_eq!(as_paid_on(AnyMana::No, AnyMana::No, &share, &total), total);
        // A hybrid symbol of the share is paid as generic; one of an additional cost is not.
        assert_eq!(as_paid_on(AnyMana::No, AnyMana::Type, &mana("{G/W}"), &mana("{G/W}{U/R}")), viewed("{1}{U/R}", 1));
    }

    #[test]
    fn mana_spent_on_the_mana_cost_pays_what_only_its_own_type_may_first() {
        // CR 609.4b: owed {B}{B}, one the mana cost's. Black pays the increase's {B}, whatever mana could pay the other.
        let (mut share, mut owed) = (mana("{B}"), mana("{B}{B}"));
        spend_on(AnyMana::No, AnyMana::Type, &mut share, &mut owed, Mana::B);
        assert_eq!((owed, share), (mana("{B}"), mana("{B}")));
        // Red pays the mana cost's {B}, which the share loses.
        spend_on(AnyMana::No, AnyMana::Type, &mut share, &mut owed, Mana::R);
        assert_eq!((owed, share), (ManaCost::ZERO, ManaCost::ZERO));
        // With the increase's {B} left, red can only pay the share's: then nothing pays the increase but black.
        let (mut share, mut owed) = (mana("{B}"), mana("{1}{B}{B}"));
        spend_on(AnyMana::No, AnyMana::Type, &mut share, &mut owed, Mana::R);
        assert_eq!((owed, share), (mana("{1}{B}"), ManaCost::ZERO));
        // A hybrid symbol of the increase is paid before the share's of the same pair.
        let (mut share, mut owed) = (mana("{G/W}"), mana("{G/W}{G/W}"));
        spend_on(AnyMana::No, AnyMana::Type, &mut share, &mut owed, Mana::G);
        let pairs = |c: &ManaCost| c.hybrid.len();
        assert_eq!((pairs(&owed), pairs(&share)), (1, 1));
        spend_on(AnyMana::No, AnyMana::Type, &mut share, &mut owed, Mana::U);
        assert_eq!((owed, share), (ManaCost::ZERO, ManaCost::ZERO));
        // Mana as though of any color for the whole total (Mycosynth Lattice) pays a symbol it covers before the share's,
        // which colorless mana could then still pay.
        let (mut share, mut owed) = (mana("{G}"), mana("{G}{U}"));
        spend_on(AnyMana::Color, AnyMana::Type, &mut share, &mut owed, Mana::G);
        assert_eq!((owed, share), (mana("{G}"), mana("{G}")));
        spend_on(AnyMana::Color, AnyMana::Type, &mut share, &mut owed, Mana::C);
        assert_eq!(owed, ManaCost::ZERO);
    }

    #[test]
    fn a_rule_for_one_spell_is_needed_only_where_the_mana_spent_could_not_pay_without_it() {
        // CR 609.4b: which symbol each unit paid is no part of the payment. {1}{G} paid with blue and green needed nothing;
        // paid with two blue it needed the rule.
        let (share, total) = (mana("{1}{G}"), mana("{1}{G}"));
        let pool = |w: u32, u: u32, g: u32| ManaPool([w, u, 0, 0, g, 0]);
        assert!(paid_with(AnyMana::No, AnyMana::No, &share, &total, &pool(0, 1, 1), &[0; 6], &[], &[], 0));
        assert!(!paid_with(AnyMana::No, AnyMana::No, &share, &total, &pool(0, 2, 0), &[0; 6], &[], &[], 0));
        assert!(paid_with(AnyMana::No, AnyMana::Type, &share, &total, &pool(0, 2, 0), &[0; 6], &[], &[], 0));
        // A green-and-white creature that convoked (CR 702.51a) pays the {G}, so blue paid only the generic mana.
        let gw = ColorSet::NONE.with(Color::Green).with(Color::White);
        assert!(paid_with(AnyMana::No, AnyMana::No, &share, &total, &pool(0, 1, 0), &[0; 6], &[], &[gw], 0));
        // {G}{W} with that creature and green mana: the creature pays the {W}, the green the {G}.
        assert!(paid_with(AnyMana::No, AnyMana::No, &mana("{G}{W}"), &mana("{G}{W}"), &pool(0, 0, 1), &[0; 6], &[], &[gw], 0));
        // A {S} symbol takes mana from a snow source (CR 107.4h): the green spent on {S}{G} was from snow, the blue not.
        let snowy = ManaCost { snow: 1, ..mana("{G}") };
        let snow_g = [0, 0, 0, 0, 1, 0];
        assert!(!paid_with(AnyMana::No, AnyMana::No, &mana("{G}"), &snowy, &pool(0, 1, 1), &snow_g, &[], &[], 0));
        assert!(paid_with(AnyMana::No, AnyMana::No, &mana("{G}"), &snowy, &pool(0, 1, 1), &[0, 1, 0, 0, 0, 0], &[], &[], 0));
        // What delve or improvise paid is generic mana's (CR 702.66a, 702.126a).
        assert!(paid_with(AnyMana::No, AnyMana::No, &share, &total, &pool(0, 0, 1), &[0; 6], &[], &[], 1));
    }

    #[test]
    fn mana_spent_while_a_wider_rule_held_pays_what_it_could_as_it_was_spent() {
        // CR 609.4b, 611.3a: {1}{G} paid with two blue, one spent while mana could be spent as though it were any color (a
        // Mycosynth Lattice since sacrificed) - that unit could pay the {G}, so the payment needed no rule for one spell. Both
        // spent after the Lattice left, it did.
        let (share, total) = (mana("{1}{G}"), mana("{1}{G}"));
        let blue = |n: u32| ManaPool([0, n, 0, 0, 0, 0]);
        let color = [stands_for(AnyMana::Color); 7];
        let any_type = [stands_for(AnyMana::Type); 7];
        assert!(paid_with(AnyMana::No, AnyMana::No, &share, &total, &blue(1), &[0; 6], &[spent_as(color, blue(1), false)], &[], 0));
        assert!(!paid_with(AnyMana::No, AnyMana::No, &share, &total, &blue(2), &[0; 6], &[], &[], 0));
        // Mana as though it were of any color pays no {C} (CR 105.1); mana of any type does (CR 106.1b).
        let (share, total) = (mana("{1}{C}"), mana("{1}{C}"));
        assert!(!paid_with(AnyMana::No, AnyMana::No, &share, &total, &blue(1), &[0; 6], &[spent_as(color, blue(1), false)], &[], 0));
        assert!(paid_with(AnyMana::No, AnyMana::No, &share, &total, &blue(1), &[0; 6], &[spent_as(any_type, blue(1), false)], &[], 0));
    }

    #[test]
    fn mana_spent_as_though_it_were_another_type_pays_what_that_type_could() {
        // CR 609.4b: {R} paid with a white unit spent while it could be spent as though it were red (Sunglasses of Urza): it
        // could pay the {R}, so the payment needed no rule for one spell; a white unit spent without that, or a blue one
        // spent with it (only white stands for red), could not.
        let (share, total) = (mana("{R}"), mana("{R}"));
        let white = ManaPool([1, 0, 0, 0, 0, 0]);
        let blue = ManaPool([0, 1, 0, 0, 0, 0]);
        let mut white_as_red = AS_ITSELF;
        white_as_red[Mana::W as usize] = 1 << Mana::R as u8;
        assert!(paid_with(AnyMana::No, AnyMana::No, &share, &total, &ManaPool::default(), &[0; 6], &[spent_as(white_as_red, white, false)], &[], 0));
        assert!(!paid_with(AnyMana::No, AnyMana::No, &share, &total, &white, &[0; 6], &[], &[], 0));
        assert!(!paid_with(AnyMana::No, AnyMana::No, &share, &total, &ManaPool::default(), &[0; 6], &[spent_as(white_as_red, blue, false)], &[], 0));
    }

    /// CR 702.51a: each creature tapped for convoke pays a hybrid symbol of a color it has, whichever of the cost's symbols
    /// it is - the fifth and sixth too (Oversoul of Dusk's {G/W}{G/W}{G/W}{G/W}{G/W}, convoke granted by Wand of the
    /// Worldsoul, and a kicker's {W/U} beside it); only what no creature paid is left.
    #[test]
    fn convoke_pays_every_hybrid_symbol_of_a_cost() {
        let white = ColorSet::NONE.with(Color::White);
        let cost = mana("{G/W}{G/W}{G/W}{G/W}{G/W}{W/U}");
        assert_eq!(convoked(&cost, &[white; 6]), ManaCost::ZERO);
        let left = convoked(&cost, &[white; 5]);
        assert_eq!((left.hybrid.len(), left.mana_value()), (1, 1));
    }
}
