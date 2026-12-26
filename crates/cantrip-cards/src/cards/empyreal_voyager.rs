use cantrip_api::*;
use cantrip_mechanics::triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT;
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player, you get that many {E} (energy counters)." (CR 510.2, 107.14, 603.2c):
/// its controller gets as many as the damage it dealt in that one event.
fn get_that_many_energy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.change_energy(item.controller, item.matched_damage_amount() as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        get_that_many_energy,
        "Whenever this creature deals combat damage to a player, you get that many {E} (energy counters).",
    )
    .damage_amount()],
    ..oracle::EMPYREAL_VOYAGER
};
