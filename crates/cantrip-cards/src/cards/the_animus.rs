use cantrip_api::*;
use cantrip_mechanics::{copy, targets, triggers};
use cantrip_oracle as oracle;

/// "Target legendary creature card from a graveyard" (CR 115.1): any player's.
fn legendary_creature_card_in_a_graveyard(q: &dyn Query, _: &Asker, t: Target) -> bool {
    targets::card_in_graveyard(q, t, &[CardType::Creature]) && matches!(t, Target::Object(id) if q.chars(id).supertypes.legendary)
}

/// "Target creature card in exile with a memory counter on it" (CR 115.1, 122.1): whatever put the card or the counter there. One exiled
/// face down has no characteristics and is no creature card (CR 406.3).
fn creature_card_in_exile_with_a_memory_counter(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if q.obj(id).zone.is(ZoneKind::Exile) && q.obj(id).counters(CounterKind::Memory) > 0 && q.chars(id).is(CardType::Creature))
}

/// "Exile up to one target legendary creature card from a graveyard with a memory counter on it" (CR 122.6).
fn exile_with_a_memory_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let exiled = g.exile(card);
    g.add_counters_by(item.controller, exiled, CounterKind::Memory, 1);
    Ok(())
}

/// "Until your next turn, target legendary creature you control becomes a copy of target creature card in exile" (CR 707.2, 611.2a).
fn legendary_creature_becomes_a_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    copy::first_target_becomes_a_copy_of_the_second(g, item, |copied| copied, Duration::UntilNextTurnOf(item.controller))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_END_STEP,
            exile_with_a_memory_counter,
            "At the beginning of your end step, exile up to one target legendary creature card from a graveyard with a memory counter on it.",
        )
        .targets(&[target(legendary_creature_card_in_a_graveyard).optional()]),
        ability(
            TAP,
            legendary_creature_becomes_a_copy,
            "{T}: Until your next turn, target legendary creature you control becomes a copy of target creature card in exile with a memory counter on it. Activate only as a sorcery.",
        )
        .targets(&[targets::LEGENDARY_CREATURE_YOU_CONTROL, target(creature_card_in_exile_with_a_memory_counter)])
        .sorcery_speed(),
    ],
    ..oracle::THE_ANIMUS
};
