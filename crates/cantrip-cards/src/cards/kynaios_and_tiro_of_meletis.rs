use cantrip_api::*;
use cantrip_mechanics::{choose, players, select, triggers};
use cantrip_oracle as oracle;

/// "Draw a card. Each player may put a land card from their hand onto the battlefield, then each opponent who didn't draws a card":
/// after the draw, every player chooses in turn order, you first, then the chosen lands enter together (CR 101.4, the rulings), and
/// then each opponent who chose none draws, in turn order (CR 121.2c). Putting a land onto the battlefield is not playing it (CR 305.4).
fn draw_then_lands_then_draws(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    g.draw(you, 1);
    g.end_sentence();
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let mut entering = Vec::new();
    players::each_in_turn(g, &players, |g, player| {
        let hand = g.state().zone(Zone::hand(player)).to_vec();
        let land = choose::select(g, player, item.object, Purpose::PutOntoBattlefield, hand, select::land_cards(select::up_to(1)))?;
        entering.extend(land.into_iter().map(|card| (card, player, false, player)));
        Ok(())
    })?;
    g.put_all_onto_battlefield_by(&entering, &[])?;
    g.end_sentence();
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&player| player != you).collect();
    for opponent in opponents {
        if !entering.iter().any(|&(_, player, ..)| player == opponent) {
            g.draw(opponent, 1);
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::YOUR_END_STEP, draw_then_lands_then_draws, "At the beginning of your end step, draw a card. Each player may put a land card from their hand onto the battlefield, then each opponent who didn't draws a card.")],
    ..oracle::KYNAIOS_AND_TIRO_OF_MELETIS
};
