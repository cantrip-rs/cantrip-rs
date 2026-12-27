use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Defending player mills ten cards." (CR 508.5, 701.17a): the player this creature attacks, or the controller of the
/// planeswalker it attacks, still so once it has left combat.
fn defending_player_mills_ten(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = g.defending_player(item.object) {
        g.mill(player, 10);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ATTACKS, defending_player_mills_ten, "Whenever this creature attacks, defending player mills ten cards.")],
    ..oracle::NEMESIS_OF_REASON
};
