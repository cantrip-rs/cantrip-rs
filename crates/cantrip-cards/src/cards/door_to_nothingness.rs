use cantrip_api::*;
use cantrip_mechanics::{mana, targets};
use cantrip_oracle as oracle;

/// "Target player loses the game." (CR 104.3e).
fn target_player_loses(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    g.lose_game(player);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[ability(
        cost("{W}{W}{U}{U}{B}{B}{R}{R}{G}{G}, {T}").and(SACRIFICE_THIS),
        target_player_loses,
        "{W}{W}{U}{U}{B}{B}{R}{R}{G}{G}, {T}, Sacrifice this artifact: Target player loses the game.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::DOOR_TO_NOTHINGNESS
};
