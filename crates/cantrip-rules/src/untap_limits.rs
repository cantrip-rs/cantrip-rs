//! Limits on the one simultaneous untap of the active player, and the types that player chooses for it (CR 502.3).
use cantrip_api::*;
use crate::{Cx, R};

/// Only live source texts are visited, including copy/component links. An empty
/// rule list never asks characteristics or allocates on behalf of this feature.
fn rules<'a>(q: &'a dyn Query, player: PlayerId) -> impl Iterator<Item = (Asker, &'static UntapLimit)> + 'a {
    q.state().battlefield().iter().flat_map(move |&source| {
        let obj = q.state().obj(source);
        let cards = q.card_table();
        let current = cards.current(obj);
        let components = match obj.copy {
            Some(ref c) if c.merged != 0 && obj.marks.face_down_as.is_none() => q.state().merged_sources(c).len(),
            _ => 0,
        };
        // A Room's unlocked doors follow its own card (`CardTable::texts`).
        let doors = cards.unlocked_door_ids(obj, current);
        let first = 1 + doors.iter().flatten().count();
        cards.texts_of(q.state(), obj, current).enumerate().flat_map(move |(i, card)| {
            let by = (i >= first && i < first + components).then(|| {
                let text = q.linked_card(card);
                Linked { object: source, text, acquired: q.state().copy_acquired(source, text) }
            });
            q.card(card).untap_limits.iter().enumerate().filter_map(move |(k, r)| {
                let asker = Asker::rule(q.card_table(), q.state(), source, obj.controller, by, card, RuleList::UntapLimits, k);
                (!q.lost_all_abilities(source) && (r.applies)(q, &asker, player)).then_some((asker, r))
            })
        })
    }).chain(emblem_rules(q, player))
}

/// All limits judge one set. Sequential per-type choices would incorrectly lose
/// alternatives when, for example, one creature is also a land (Smoke's ruling).
/// AsManyAsCan demands an inclusion-maximal set, not a largest-cardinality set:
/// choosing that animated land may preclude both another land and another creature.
fn allowed(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    let mut result = Verdict { complete: true, addable: Bits::new(choice.candidates.len(), true) };
    for (asker, rule) in rules(q, choice.chooser) {
        let matches = |id| (rule.permanents)(q, &asker, id);
        let n = choice.selected.iter().filter(|&&id| matches(id)).count();
        result.complete &= n as u64 <= u64::from(rule.amount);
        if n as u64 >= u64::from(rule.amount) {
            for (i, &id) in choice.candidates.iter().enumerate() {
                if matches(id) { result.addable.set(i, false); }
            }
        }
    }
    result
}
const LIMITS: &[Part] = &[cantrip_api::select::part(&(allowed as SelectFn), 0, "within each active untap limit")];

/// The types `player` chooses to untap by the rules that have them choose one (`UntapChoice`), asked before anything is
/// determined to untap: only a permanent of every one of them does. Not asked of a player with nothing tapped, whose choice
/// could make no difference.
pub(crate) fn chosen_types(cx: &mut Cx, player: PlayerId) -> R<Vec<CardType>> {
    let choices = crate::static_rules::untap_choices(cx, player);
    if choices.is_empty() || !cx.s().battlefield().iter().any(|&id| cx.s().obj(id).tapped && cx.s().obj(id).controller == player) {
        return Ok(Vec::new());
    }
    let mut chosen = Vec::with_capacity(choices.len());
    for (text, choice) in choices {
        let eligible: Vec<u8> = (0..choice.types.len() as u8).collect();
        let modes = eligible.iter().map(|&i| Label::Option(text.card, i)).collect();
        let ask = RequestKind::ChooseModes { source: text.id, modes, eligible, count: 1, at_most: 0, affordable: Vec::new(), additional_cost: false, repeat: false, pawprints: Vec::new() };
        match cx.ask_rule(player, ask)? {
            Some(Answer::Modes(picked)) => chosen.extend(picked.first().map(|&i| choice.types[usize::from(i)])),
            _ => break,
        }
    }
    Ok(chosen)
}

/// `untapping` cut to what the limits allow, as `player` chooses.
pub(crate) fn restrict(cx: &mut Cx, player: PlayerId, untapping: &mut Vec<ObjectId>) -> R<()> {
    let limits: Vec<_> = rules(cx, player).collect();
    if limits.is_empty() { return Ok(()) }
    // Impossible untaps cannot consume a quota; a stun replacement, by contrast,
    // still replaces one of the chosen untaps and therefore consumes its slot.
    untapping.retain(|&id| !crate::static_rules::cant_become_untapped(cx, cx.cards(), id)
        && !limits.iter().any(|(asker, rule)| rule.amount == 0 && (rule.permanents)(cx, asker, id)));
    let Some((source, _)) = limits.iter().find(|(asker, rule)| {
        untapping.iter().filter(|&&id| (rule.permanents)(cx, asker, id)).count() as u64 > u64::from(rule.amount)
    }) else { return Ok(()) };
    let source = source.source;
    // Permanents no limit concerns still untap without a question.
    let candidates: Vec<_> = untapping.iter().copied().filter(|&id| limits.iter().any(|(asker, rule)| (rule.permanents)(cx, asker, id))).collect();
    let count = u32::try_from(candidates.len()).unwrap_or(u32::MAX);
    let rule = Selection::of(Count::AsManyAsCan(count), LIMITS).called("permanent to untap");
    let request = RequestKind::ChooseCards { source, purpose: Purpose::Untap, cards: candidates.clone(), rule: Box::new(rule) };
    let chosen = match cx.ask_rule(player, request)? { Some(Answer::Cards(ids)) => ids, _ => Vec::new() };
    untapping.retain(|id| !candidates.contains(id) || chosen.contains(id));
    Ok(())
}

/// The limits of the emblems (CR 114.4): of the command zone the emblems alone, as a commander's abilities function on the
/// battlefield (CR 113.6). An emblem is no copy and loses no abilities, so its one text is read as it is.
fn emblem_rules<'a>(q: &'a dyn Query, player: PlayerId) -> impl Iterator<Item = (Asker, &'static UntapLimit)> + 'a {
    let cards = q.card_table();
    q.state().zone(Zone::COMMAND).iter().filter(move |&&id| cards.is_emblem(q.state().obj(id))).flat_map(move |&emblem| {
        let obj = q.state().obj(emblem);
        q.card(obj.card).untap_limits.iter().enumerate().filter_map(move |(k, r)| {
            let asker = Asker::rule(cards, q.state(), emblem, obj.controller, None, obj.card, RuleList::UntapLimits, k);
            (r.applies)(q, &asker, player).then_some((asker, r))
        })
    })
}
