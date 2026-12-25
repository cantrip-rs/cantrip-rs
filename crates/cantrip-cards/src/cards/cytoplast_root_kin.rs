use cantrip_api::*;
use cantrip_mechanics::{effects, graft::graft, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on each other creature you control with a +1/+1 counter on it" (CR 608.2h): the ones with a counter as this
/// resolves, all at once.
fn counter_on_each_other(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut creatures = effects::creatures_you_control_with_plus_one_counters(g, item.controller);
    creatures.retain(|&id| id != item.object);
    effects::counters_on_each(g, &creatures, CounterKind::PlusOne, 1);
    Ok(())
}

/// "Move a +1/+1 counter from target creature you control onto this creature" (CR 122.5): nothing moves from this creature onto
/// itself, or once this creature has left the battlefield.
fn move_onto_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.move_counters(creature, item.object, CounterKind::PlusOne, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_plus_one_counters::<4>),
    abilities: &[
        graft("Graft 4 (This creature enters with four +1/+1 counters on it. Whenever another creature enters, you may move a +1/+1 counter from this creature onto it.)"),
        triggered(
            THIS_ENTERS,
            counter_on_each_other,
            "When this creature enters, put a +1/+1 counter on each other creature you control with a +1/+1 counter on it.",
        ),
        ability(cost("{2}"), move_onto_this, "{2}: Move a +1/+1 counter from target creature you control onto this creature.")
            .targets(&[targets::CREATURE_YOU_CONTROL]),
    ],
    ..oracle::CYTOPLAST_ROOT_KIN
};
