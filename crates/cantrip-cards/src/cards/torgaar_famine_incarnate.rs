use cantrip_api::*;
use cantrip_mechanics::targets::filters::creature;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Up to one target player's life total becomes half their starting life total, rounded down" (CR 119.5, 107.1a): the player gains or
/// loses the difference.
fn life_total_becomes_half_their_starting_life_total(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.target(0).player() else { return Ok(()) };
    let half = g.state().player(player).starting_life / 2;
    g.set_life_total(player, half);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "As an additional cost to cast this spell, you may sacrifice any number of creatures. This spell costs {2} less to cast for each
    // creature sacrificed this way" (CR 601.2b, 601.2f, 118.7a): how many is announced, the total cost determined with it, and which
    // ones chosen as it is paid.
    additional_cost: Some(measured(&pay::chosen::SACRIFICE, creature).less_for_each(2)),
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        life_total_becomes_half_their_starting_life_total,
        "When Torgaar enters, up to one target player's life total becomes half their starting life total, rounded down.",
    )
    .targets(&[targets::PLAYER.optional()])],
    ..oracle::TORGAAR_FAMINE_INCARNATE
};
