//! Escape--[cost], Exile N other cards from your graveyard (CR 702.138a): "You may cast this card from your graveyard
//! by paying [cost] rather than paying its mana cost" (CR 118.9). Bloodbraid Challenger, From the Catacombs, Phlage,
//! Titan of Fire's Fury and Uro, Titan of Nature's Wrath print it; Underworld Breach grants it to every nonland card in
//! its controller's graveyard (CR 113.6).
//!
//! A card with escape lists `way(cost, exile, text)` among its ways, and a permanent that gives escape lists `granted(cost)`
//! among its granted ways: both are marked `WayKind::Escape`. "Escaped" (CR 702.138b) asks the spell's `Cast` record in the
//! history which way it was cast by, its own or a granted one (`escaped`), which `sacrifice_unless_escaped` does for
//! Kroxa, Phlage and Uro.

use crate::triggers::THIS_ENTERS;
use cantrip_api::*;

/// The escape cost: `cost` and the exiling of `exile` other cards from the graveyard (CR 702.138a).
pub const fn cost(cost: ManaCost, exile: u32) -> Cost {
    Cost { mana: cost, ..exile_from_graveyard(exile) }
}

/// The alternative cost of escape: cast from the graveyard for `cost`, exiling `exile` other cards from it. `text` is the
/// way's full text.
pub const fn way(mana: ManaCost, exile: u32, text: &'static str) -> WayDef {
    cantrip_api::way(cost(mana, exile), ZoneKind::Graveyard, text).kind(WayKind::Escape)
}

/// Escape whose cost also exiles a permanent you control that passes `filter` (CR 702.138a, 118.3): "Escape--{4}{G}{U},
/// Exile a land you control, Exile five other cards from your graveyard" (Lunar Hatchling). The permanent is chosen as the
/// cost is chosen and exiled as it is paid (CR 601.2b, 601.2h). `text` is the way's full text.
pub const fn way_exiling_permanent(mana: ManaCost, exile: u32, filter: ObjectFilter, text: &'static str) -> WayDef {
    cantrip_api::way(cost(mana, exile).and(Cost::exile_permanents(1, filter)), ZoneKind::Graveyard, text).kind(WayKind::Escape)
}

/// Escape a permanent gives cards in its controller's graveyard (CR 702.138a, 113.6, 604): "each nonland card in your
/// graveyard has escape" (Underworld Breach). `cost` is the escape cost of each card, or none for one without escape.
pub const fn granted(cost: GrantedCost) -> GrantedWay {
    GrantedWay { text: "Escape", cost, kind: WayKind::Escape, ..GrantedWay::CAST }
}

/// The name of the escape an effect gives, by the number of other cards it exiles. Cards given escape by two different
/// effects are told apart by it: a way that exiles two takes no card that was given the one that exiles three.
const fn given_name(exile: u32) -> &'static str {
    match exile {
        2 => "Escape (exile two other cards)",
        3 => "Escape (exile three other cards)",
        _ => panic!("no escape is given that exiles that many"),
    }
}

/// Escape as an effect gives it to a card (CR 613.1f), to list among the giving card's `delayed`, `EXILE` the cards its cost
/// exiles. It changes no characteristic: it is what `given_way::<EXILE>` looks for on a card.
pub const fn given<const EXILE: u32>() -> AbilityDef {
    granted_static(Layer::Ability, changes_nothing, given_name(EXILE))
}

fn changes_nothing(_: &dyn LayerQuery, _: ObjectId, _: &mut Chars) {}

/// Whether the object has the escape named `name` an effect gave it (`given`), among the abilities the layers leave it (CR 613.1f).
fn has_been_given_it(q: &dyn Query, id: ObjectId, name: &str) -> bool {
    q.chars(id).abilities().filter(|r| r.is_delayed()).any(|r| {
        matches!(q.card(r.card).delayed.get((r.index - AbilityRef::DELAYED) as usize), Some(AbilityDef::Static(s)) if s.text == name)
    })
}

/// The cast a given escape allows its card's owner (CR 702.138a), to list first among the giving card's `lasting_ways`: "the escape cost
/// is equal to its mana cost plus exile `EXILE` other cards from your graveyard", the mana cost that of the card as the spell it would be
/// cast as (CR 601.3e). A card with no mana cost can't be cast so (CR 118.6). It is offered by the name that says how many it exiles, so that
/// the owner of a card given two escapes can tell which is which as they choose (CR 601.2b).
pub const fn given_way<const EXILE: u32>() -> GrantedWay {
    let way = granted(|q, asker, card, caster| {
        if caster != asker.controller || q.obj(card).owner != caster || !has_been_given_it(q, card, given_name(EXILE)) {
            return None;
        }
        let def = q.card(q.chars(card).card);
        def.has_cost.then(|| cost(def.cost, EXILE))
    });
    GrantedWay { text: given_name(EXILE), ..way }
}

/// "Target [card] in your graveyard gains escape until end of turn" (CR 702.138a, 611.2a): the target, if it is still legal, gets the
/// card's `delayed` ability number `given` (`given`), and its owner may cast it by `given_way` while it has it. Confession Dial and
/// Desdemona, Freedom's Edge print it.
pub fn first_target_gains_it(g: &mut dyn Game, item: &StackItem, given: u8) {
    let Some(card) = crate::targets::object(g, item, 0) else { return };
    // One instruction: the ability and the leave to cast by it.
    instruction(g, |g| {
        g.add_effect(item.object, card, EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, given)), Duration::EndOfTurn);
        g.give_a_way_this_turn(item, item.controller, 0, false);
    });
}

/// "Exile any number of other cards from your graveyard with N or more card types among them" (CR 702.138a, 205.2a), N its
/// number: as many of the payer's graveyard, the source apart, as they choose as the cost is paid (CR 601.2h), each card's types
/// read there; a choice with fewer types among it pays nothing, and the cast is taken back or, as an ability resolves, the payer
/// is asked again (CR 734.1). Card types, not supertypes or subtypes (Nethergoyf's rulings). Nethergoyf's escape
/// (`way_by_types`) and Winter, Cynical Opportunist's end step (`exile_cards_with_types_among`) take it.
static EXILE_BY_TYPES: pay::PayRule = pay::PayRule {
    does: pay::Does::new(pay::Act::Remove, pay::Zones::GRAVEYARD, pay::Zones::EXILE),
    takes: |q, p| {
        let from = p.graveyard(q);
        let rule = select::Selection::new(select::Count::UpTo(u32::try_from(from.len()).unwrap_or(u32::MAX)));
        pay::Take { from, rule, slots: Vec::new() }
    },
    able: |q, p| crate::card_types_among(q, &p.graveyard(q)) >= p.n.max(1) as usize,
    pay: |g, p, chosen| {
        if crate::card_types_among(g, chosen) < p.n.max(1) as usize {
            return Ok(None);
        }
        g.exile_all(chosen);
        Ok(Some(chosen.to_vec()))
    },
    words: |_, p| format!("Exile cards with {} card types", p.n),
    ..pay::PayRule::NOTHING
};

/// Escape whose exile is "any number of other cards from your graveyard with `types` or more card types among them"
/// (CR 702.138a, `EXILE_BY_TYPES`): the cards exiled are chosen as the cost is paid. `text` is the way's full text. Nethergoyf
/// prints it.
pub const fn way_by_types(mana: ManaCost, types: u8, text: &'static str) -> WayDef {
    cantrip_api::way(Cost { mana, ..part(&EXILE_BY_TYPES, types as u32) }, ZoneKind::Graveyard, text).kind(WayKind::Escape)
}

/// "Exile any number of cards from your graveyard with `types` or more card types among them" as a cost paid while an ability
/// resolves (CR 118.12, `EXILE_BY_TYPES`), for `Game::may_pay_counted`: with fewer types in the whole graveyard it can't be paid.
/// Winter, Cynical Opportunist prints it.
pub const fn exile_cards_with_types_among(types: u8) -> Cost {
    part(&EXILE_BY_TYPES, types as u32)
}

/// Whether `id` escaped (CR 702.138b): it is a spell, or the permanent a spell became as it resolved (CR 400.7, 608.3), that
/// was cast from a graveyard with an escape ability - the card's own, or one a permanent gave it (Underworld Breach), never
/// another permission (the rulings: "if it was cast using any permission other than an escape ability"). Read from the
/// spell's `Cast` record: a copy of a spell was not cast (CR 707.10), and a permanent put onto the battlefield was never a
/// spell, so neither escaped.
pub fn escaped(q: &dyn Query, id: ObjectId) -> bool {
    crate::history::cast_way_kind(q, id) == Some(WayKind::Escape)
}

/// "Sacrifice it unless it escaped": always triggers, and is judged as it resolves (CR 702.138b, 701.21a).
fn sacrifice_unless_escaped_effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !escaped(g, item.object) && g.obj(item.object).became.is_none() {
        g.sacrifice(item.controller, &[item.object]);
    }
    Ok(())
}

/// "When this enters, sacrifice it unless it escaped": `text` names the card.
pub const fn sacrifice_unless_escaped(text: &'static str) -> AbilityDef {
    triggered(THIS_ENTERS, sacrifice_unless_escaped_effect, text)
}

/// "This creature escapes with N +1/+1 counters on it" (CR 702.138c, 614.1c, 122.1a): if it escaped (`escaped`, CR 702.138b),
/// it enters with `N` +1/+1 counters on it. A replacement of how it enters, so the counters are there as it arrives: no
/// trigger, nothing on the stack. It enters bare when it was cast any other way. Ox of Agonas (one), Woe Strider (two),
/// Voracious Typhon (three) and Chainweb Aracnir (three) print it, and `N` is what each prints.
pub fn escapes_with<const N: i32>(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    if escaped(g, entering.object) {
        entering.counters[CounterKind::PlusOne as usize] += N;
    }
    Ok(())
}
