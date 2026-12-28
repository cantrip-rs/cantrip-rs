use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "That player mills a card" (CR 701.17a): the player whose upkeep it is, whoever controls the Beads.
fn that_player_mills_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = item.subject.player() {
        g.mill(player, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::EACH_PLAYERS_UPKEEP, that_player_mills_a_card,
        "At the beginning of each player's upkeep, that player mills a card.")],
    ..oracle::WORRY_BEADS
};
