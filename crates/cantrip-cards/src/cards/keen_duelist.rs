use cantrip_api::*;
use cantrip_mechanics::{targets, top_of_library, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// "You and target opponent each reveal the top card of your library. You each lose life equal to the mana value of the card
/// revealed by the other player. You each put the card you revealed into your hand." The controller and the target opponent
/// reveal in that order; an opponent target that is no longer legal makes the whole ability not resolve (CR 608.2b). An empty
/// library reveals nothing (CR 701.20), so the other player loses no life for it; each life loss is the mana value of the other's
/// card as it was revealed (CR 608.2h), then the revealed cards move to hand (a move, not a draw).
fn reveal_and_trade(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let players = [item.controller, opponent];
    let mut revealed: Vec<Option<(ObjectId, u32)>> = Vec::new();
    for &player in &players {
        let top = top_of_library(g, player, 1).first().copied();
        revealed.push(top.map(|card| {
            let value = g.mana_value(card);
            g.reveal(player, &[card]);
            (card, value)
        }));
    }
    g.end_sentence();
    let losses: Vec<(PlayerId, i32)> = players
        .iter()
        .enumerate()
        .filter_map(|(i, &player)| revealed.get(1 - i).copied().flatten().map(|(_, value)| (player, value as i32)))
        .collect();
    g.lose_life_together(&losses);
    g.end_sentence();
    let cards: Vec<ObjectId> = revealed.into_iter().flatten().map(|(card, _)| card).collect();
    g.return_to_hand_revealed(&cards);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_UPKEEP,
        reveal_and_trade,
        "At the beginning of your upkeep, you and target opponent each reveal the top card of your library. You each lose life equal to the mana value of the card revealed by the other player. You each put the card you revealed into your hand.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::KEEN_DUELIST
};
