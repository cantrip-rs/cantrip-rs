use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target player gains 7 life and draws two cards" (CR 119.3, 121.1, 608.2b): both happen to the player the spell targeted, and
/// nothing happens if that target is no longer legal.
fn target_player_gains_seven_life_and_draws_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    g.gain_life(player, 7);
    g.draw(player, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], target_player_gains_seven_life_and_draws_two),
    ..oracle::KISS_OF_THE_AMESHA
};
