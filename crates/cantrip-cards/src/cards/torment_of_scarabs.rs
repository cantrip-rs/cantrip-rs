use cantrip_api::*;
use cantrip_mechanics::{players, targets, triggers};
use cantrip_oracle as oracle;

/// "That player loses 3 life unless they sacrifice a nonland permanent of their choice or discard a card" (CR 608.2d, 119.3): that
/// player, whose upkeep it is, chooses as it resolves.
fn that_player_loses_three_unless(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    players::player_loses_life_unless_sacrifices_or_discards::<3>(g, item, player)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ENCHANTED_PLAYERS_UPKEEP,
        that_player_loses_three_unless,
        "At the beginning of enchanted player's upkeep, that player loses 3 life unless they sacrifice a nonland permanent of their choice or discard a card.",
    )],
    enchant: Some(targets::PLAYER),
    labels: &["Sacrifice a nonland permanent", "Discard a card", "Lose 3 life"],
    ..oracle::TORMENT_OF_SCARABS
};
