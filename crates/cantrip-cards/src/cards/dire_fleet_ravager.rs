use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "When this creature enters, each player loses a third of their life, rounded up." (CR 119.3, 107.1a, 101.4)
/// Every player's loss is worked out from the life it is at when the ability resolves, then all lose together, as one event.
fn each_player_loses_third_of_life(g: &mut dyn Game, _item: &StackItem) -> Result<(), Suspend> {
    let losses: Vec<(PlayerId, i32)> = g
        .state()
        .apnap()
        .map(|player| {
            let life = g.state().player(player).life.max(0);
            (player, (life + 2) / 3)
        })
        .collect();
    g.lose_life_together(&losses);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        each_player_loses_third_of_life,
        "When this creature enters, each player loses a third of their life, rounded up.",
    )],
    ..oracle::DIRE_FLEET_RAVAGER
};
