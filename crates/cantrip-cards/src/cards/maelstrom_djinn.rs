use cantrip_api::*;
use cantrip_mechanics::{morph, triggers, vanishing};
use cantrip_oracle as oracle;

/// "Put two time counters on it and it gains vanishing" (CR 702.63a, 611.2a): one instruction. Vanishing has no duration, so this creature
/// keeps it and its time counters if it is turned face down again, and gains another as it is next turned up (the rulings): every
/// instance works by itself (CR 702.63c). Vanishing without a number puts no counters on it (CR 702.63b).
fn two_time_counters_and_vanishing(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    instruction(g, |g| {
        g.add_counters(item.object, CounterKind::Time, 2);
        for index in 0..2 {
            g.add_effect(item.object, item.object, EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, index)), Duration::Indefinite);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{2}{U}")), "Morph {2}{U}")],
    abilities: &[triggered(
        triggers::THIS_TURNED_FACE_UP,
        two_time_counters_and_vanishing,
        "When this creature is turned face up, put two time counters on it and it gains vanishing. (At the beginning of your upkeep, remove a time counter from it. When the last is removed, sacrifice it.)",
    )],
    // Vanishing's two triggered abilities, which it gains.
    delayed: &[vanishing::UPKEEP, vanishing::LAST_REMOVED],
    ..oracle::MAELSTROM_DJINN
};
