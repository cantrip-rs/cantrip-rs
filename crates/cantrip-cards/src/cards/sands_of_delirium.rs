use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target player mills X cards" (CR 107.3a, 701.17a): X as announced for the cost, zero included; a library with fewer cards is
/// milled whole (CR 701.17b, the ruling).
fn target_player_mills_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = targets::player(g, item, 0) {
        g.mill(player, item.x);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{X}").and(TAP), target_player_mills_x, "{X}, {T}: Target player mills X cards.")
        .targets(&[targets::PLAYER])],
    ..oracle::SANDS_OF_DELIRIUM
};
