use cantrip_api::*;
use cantrip_mechanics::{targets, untapped_artifact_you_control};
use cantrip_oracle as oracle;

/// "Target opponent loses X life", X being the X paid in {X} and the number of artifacts tapped for the cost, as the ability
/// resolves (CR 107.3a, 601.2b): the one number throughout (`item.x`).
fn target_opponent_loses_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    g.lose_life(player, item.x as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{X}").and(TAP).and(tap_x_untapped(untapped_artifact_you_control)),
        target_opponent_loses_x,
        "Relentless March — {X}, {T}, Tap X untapped artifacts you control: Target opponent loses X life.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::NECRON_OVERLORD
};
