use cantrip_api::*;
use cantrip_mechanics::{top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Each player reveals the top card of their library, loses life equal to that card's mana value, then puts it into their hand." (CR
/// 701.20a, 101.4, 119.3, 401.4): everyone reveals, everyone loses the life at once, and then all the cards go to their owners' hands
/// together. They are put there, not drawn (CR 121.5). A player with no library reveals nothing.
fn each_player_reveals_and_pays(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let mut revealed: Vec<(PlayerId, ObjectId)> = Vec::new();
    for player in g.state().apnap().collect::<Vec<_>>() {
        if let Some(&top) = top_of_library(g, player, 1).first() {
            g.reveal(player, &[top]);
            revealed.push((player, top));
        }
    }
    let losses: Vec<(PlayerId, i32)> = revealed.iter().map(|&(player, card)| (player, g.mana_value(card) as i32)).collect();
    g.lose_life_together(&losses);
    g.end_sentence();
    let cards: Vec<ObjectId> = revealed.into_iter().map(|(_, card)| card).collect();
    g.return_to_hand_revealed(&cards);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        each_player_reveals_and_pays,
        "At the beginning of your upkeep, each player reveals the top card of their library, loses life equal to that card's mana value, then puts it into their hand.",
    )],
    ..oracle::DUSKMANTLE_SEER
};
