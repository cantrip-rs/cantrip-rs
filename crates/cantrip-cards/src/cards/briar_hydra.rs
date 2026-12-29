use cantrip_api::*;
use cantrip_mechanics::{domain, targets, triggers};
use cantrip_oracle as oracle;

/// "Domain \u{2014} Whenever this creature deals combat damage to a player, put X +1/+1 counters on target creature you control, where X is the
/// number of basic land types among lands you control." (CR 510.2, 603.2, 122.1, 305.6): X is counted as the trigger resolves, for its
/// controller, and nothing is put on if the target is no longer there (CR 608.2b).
fn put_a_counter_per_type_on_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = domain::count(g, item.controller) as i32;
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(creature, CounterKind::PlusOne, n);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        put_a_counter_per_type_on_target,
        "Domain \u{2014} Whenever this creature deals combat damage to a player, put X +1/+1 counters on target creature you control, where X is the number of basic land types among lands you control.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::BRIAR_HYDRA
};
