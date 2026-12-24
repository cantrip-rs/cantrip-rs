use cantrip_api::*;
use cantrip_mechanics::{pump, targets, triggers::YOU_ATTACK};
use cantrip_oracle as oracle;

/// "If it's attacking a battle" (CR 508.1b): the creature is attacking a battle as this resolves, read from the attack it made.
fn attacking_a_battle(g: &dyn Game, creature: ObjectId) -> bool {
    g.state().attackers.iter().any(|a| a.id == creature && a.attacked_as.has(CardType::Battle))
}

/// "Target attacking creature gets +1/+1 until end of turn. If it's attacking a battle, put a +1/+1 counter on it instead."
fn pump_or_counter_on_attacker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    if attacking_a_battle(g, creature) {
        g.add_counters(creature, CounterKind::PlusOne, 1);
    } else {
        pump(g, item.object, creature, 1, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOU_ATTACK,
        pump_or_counter_on_attacker,
        "Whenever you attack, target attacking creature gets +1/+1 until end of turn. If it's attacking a battle, put a +1/+1 counter on it instead.",
    )
    .targets(&[targets::ATTACKING_CREATURE])],
    ..oracle::RAMPAGING_GEODERM
};
