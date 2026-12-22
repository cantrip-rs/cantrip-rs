use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_oracle as oracle;

/// "Put a shield counter on target creature you control" (CR 122.1c): the first target still legal as this resolves, nothing if it
/// is gone. The shield counter's replacement (a destruction or damage it would do is replaced by removing the counter) is the core's.
fn shield_on_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(object) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(object, CounterKind::Shield, 1);
    Ok(())
}

/// Brokers Veteran: "When this creature dies, put a shield counter on target creature you control" (CR 603.10a), targeted as the
/// trigger goes on the stack (CR 603.3d).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        shield_on_target,
        "When this creature dies, put a shield counter on target creature you control. (If it would be dealt damage or destroyed, remove a shield counter from it instead.)",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::BROKERS_VETERAN
};
