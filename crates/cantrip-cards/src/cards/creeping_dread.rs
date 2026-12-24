use cantrip_api::*;
use cantrip_mechanics::{each_discards_a_card, hand, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// "Each player discards a card. Each opponent who discarded a card that shares a card type with the card you discarded loses 3
/// life" (CR 701.9, 101.4, 205.2). Everyone chooses in turn order from the active player and the cards are discarded together; an
/// empty hand chooses nothing. Each card is judged as it was discarded: one that has no known characteristics where it went has no
/// type (CR 701.9c). With no card of the controller's discarded, no opponent shares a type, so nobody loses life (rulings
/// 2016-04-08). The opponents lose together.
fn each_player_discards_then_opponents_who_shared_a_type_lose_3(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let types: Vec<(PlayerId, TypeSet)> = each_discards_a_card(g, &players, item.object)?
        .into_iter()
        .filter_map(|card| {
            let discard = hand::discard_of(g, card)?;
            let types = hand::discarded_card(g, discard)?.1?.types;
            Some((discard.player()?, types))
        })
        .collect();
    let Some(&(_, yours)) = types.iter().find(|&&(player, _)| player == item.controller) else { return Ok(()) };
    let losses: Vec<(PlayerId, i32)> = types
        .iter()
        .filter(|&&(player, theirs)| player != item.controller && theirs.iter().any(|t| yours.has(t)))
        .map(|&(player, _)| (player, 3))
        .collect();
    g.lose_life_together(&losses);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_UPKEEP,
        each_player_discards_then_opponents_who_shared_a_type_lose_3,
        "At the beginning of your upkeep, each player discards a card. Each opponent who discarded a card that shares a card type with the card you discarded loses 3 life. (Players reveal the discarded cards simultaneously.)",
    )],
    ..oracle::CREEPING_DREAD
};
