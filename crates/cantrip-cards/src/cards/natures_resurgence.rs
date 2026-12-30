use cantrip_api::*;
use cantrip_mechanics::creature_cards_in_graveyard;
use cantrip_oracle as oracle;

/// "Each player draws a card for each creature card in their graveyard." (CR 121.2, 608.2h): each player's number is counted once,
/// before anyone draws, so what replaces a player's draw (Words of Waste) changes nobody's; then each player in turn order draws
/// theirs (CR 121.2c). A player with no creature card there draws nothing.
fn each_player_draws_for_each_creature_card_in_their_graveyard(g: &mut dyn Game, _item: &StackItem) -> Result<(), Suspend> {
    let draws: Vec<(PlayerId, u32)> = g.state().apnap().map(|player| (player, creature_cards_in_graveyard(g, player) as u32)).collect();
    for (player, count) in draws {
        g.draw(player, count);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], each_player_draws_for_each_creature_card_in_their_graveyard), ..oracle::NATURES_RESURGENCE };
