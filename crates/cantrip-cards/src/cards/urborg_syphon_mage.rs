use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Each other player loses 2 life. You gain life equal to the life lost this way." (CR 119.3, 608.2c): in a game without teams
/// every other player is an opponent, so the life is lost together and the controller gains only what was actually lost.
fn each_other_player_loses_2_you_gain_life_lost(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::each_opponent_loses_life_you_gain_life_lost(g, item.controller, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{B}, {T}").and(discard_cards(1)),
        each_other_player_loses_2_you_gain_life_lost,
        "{2}{B}, {T}, Discard a card: Each other player loses 2 life. You gain life equal to the life lost this way.",
    )],
    ..oracle::URBORG_SYPHON_MAGE
};
