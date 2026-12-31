use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target player shuffles." (CR 701.24a, 608.2b): their library; nothing if they are no longer a legal target.
fn target_player_shuffles(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = targets::player(g, item, 0) {
        g.shuffle(player);
    }
    Ok(())
}

/// "Players play with the top card of their libraries revealed." (CR 401.5).
pub static CARD: CardDef = CardDef {
    play_rules: &[PlayRule::PlayersRevealLibraryTop],
    abilities: &[ability(TAP.and(SACRIFICE_THIS), target_player_shuffles, "{T}, Sacrifice this artifact: Target player shuffles.")
        .targets(&[targets::PLAYER])],
    ..oracle::LANTERN_OF_INSIGHT
};
