use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::{A_NONLAND_CARD_IS_MILLED, DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT};
use cantrip_oracle as oracle;

/// "They get four rad counters" (CR 122.1i): the player this creature dealt combat damage to. One who has left the game
/// (that damage having killed them) gets none, which the engine sees to (CR 800.4a).
fn they_get_four_rad_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    g.give_rad(player, 4);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            they_get_four_rad_counters,
            "Whenever this creature deals combat damage to a player, they get four rad counters.",
        ),
        // "A player mills a nonland card": each card is one triggering (the ruling of 2024-03-08), whoever milled it.
        triggered(A_NONLAND_CARD_IS_MILLED, effects::gain_one_life, "Whenever a player mills a nonland card, you gain 1 life."),
    ],
    ..oracle::GLOWING_ONE
};
