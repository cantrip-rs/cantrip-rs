use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Whenever a source deals damage to this creature, that source's controller gets a poison counter" (CR 603.2, 122.1): the
/// controller of the damage source gets one poison counter, whatever the damage's amount or form.
fn sources_controller_gets_a_poison_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(source) = item.subject.object() {
        let controller = g.controller(source);
        g.give_poison(controller, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::A_SOURCE_DEALS_DAMAGE_TO_THIS,
        sources_controller_gets_a_poison_counter,
        "Whenever a source deals damage to this creature, that source's controller gets a poison counter.",
    )],
    ..oracle::REAPER_OF_SHEOLDRED
};
