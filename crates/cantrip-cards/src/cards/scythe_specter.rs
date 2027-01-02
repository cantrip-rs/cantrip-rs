use cantrip_api::*;
use cantrip_mechanics::{each_discards_a_card, hand, triggers};
use cantrip_oracle as oracle;

/// "Each opponent discards a card. Each player who discarded a card with the greatest mana value among cards discarded this way loses life
/// equal to that mana value." (CR 701.9, 101.4, 119.3): the opponents choose in turn order and the cards go together; then everyone
/// whose card ties for the greatest mana value loses that much life at once. A card nobody may see the characteristics of has no mana
/// value to compare (CR 701.9c).
fn each_opponent_discards_and_the_greatest_lose_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| g.state().opponents(you).any(|o| o == p)).collect();
    let discarded = each_discards_a_card(g, &opponents, item.object)?;
    let values: Vec<(PlayerId, i32)> = discarded
        .into_iter()
        .filter(|&card| hand::discarded_chars(g, card).is_some())
        .map(|card| (g.obj(card).owner, g.mana_value(card) as i32))
        .collect();
    let greatest = values.iter().map(|&(_, value)| value).max().unwrap_or(0);
    g.end_sentence();
    let losses: Vec<(PlayerId, i32)> = values.into_iter().filter(|&(_, value)| value == greatest).collect();
    g.lose_life_together(&losses);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        each_opponent_discards_and_the_greatest_lose_life,
        "Whenever this creature deals combat damage to a player, each opponent discards a card. Each player who discarded a card with the greatest mana value among cards discarded this way loses life equal to that mana value.",
    )],
    ..oracle::SCYTHE_SPECTER
};
