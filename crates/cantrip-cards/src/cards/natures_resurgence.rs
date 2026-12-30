use cantrip_api::*;
use cantrip_mechanics::creature_cards_in_graveyard;
use cantrip_oracle as oracle;

/// "Each player draws a card for each creature card in their graveyard." (CR 121.2, 608.2h): each player in turn order draws
/// one card for each creature card in that player's own graveyard as this resolves; a player with none draws nothing.
fn each_player_draws_for_each_creature_card_in_their_graveyard(g: &mut dyn Game, _item: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    for player in players {
        let count = creature_cards_in_graveyard(g, player) as u32;
        g.draw(player, count);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], each_player_draws_for_each_creature_card_in_their_graveyard), ..oracle::NATURES_RESURGENCE };
