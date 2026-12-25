use cantrip_api::*;
use cantrip_mechanics::{lands, permanents_with_subtype_you_control};
use cantrip_oracle as oracle;

/// "{T}: Each player loses 1 life for each Swamp they control." (CR 119.3): each player still in the game loses one life for
/// each Swamp that player controls, counted once as the ability resolves, the losses together in turn order from the active player.
fn each_player_loses_1_for_each_swamp_they_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let swamp = lands::word(g, item.object, lands::sub(Subtype::Swamp));
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let losses: Vec<(PlayerId, i32)> = players.into_iter().map(|p| (p, permanents_with_subtype_you_control(g, p, swamp) as i32)).collect();
    g.lose_life_together(&losses);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        each_player_loses_1_for_each_swamp_they_control,
        "{T}: Each player loses 1 life for each Swamp they control.",
    )],
    ..oracle::STERN_JUDGE
};
