use cantrip_api::*;
use cantrip_mechanics::{lands, targets, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// "Put a lore counter on target Saga you control." (CR 122.1, 715.2b): the Saga's next chapter ability triggers if it now has
/// at least as many lore counters as that chapter's number and had fewer before, before blockers are declared.
fn put_lore_counter_on_saga(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(saga) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(saga, CounterKind::Lore, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        put_lore_counter_on_saga,
        "Whenever this creature attacks, put a lore counter on target Saga you control.",
    )
    .targets(&[target(targets::permanent_of_subtype_you_control::<{ lands::sub(Subtype::Saga) }>)])],
    ..oracle::KELDON_WARCALLER
};
