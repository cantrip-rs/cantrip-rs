use cantrip_api::*;
use cantrip_mechanics::{sacrifice_chosen, targets, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of enchanted player's upkeep, that player sacrifices a creature or planeswalker of their choice. If the player
/// can't, they lose 5 life." (CR 503.1a, 701.21a, 119.3): they lose the life when nothing was sacrificed.
fn sacrifice_creature_or_planeswalker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    if sacrifice_chosen(g, player, item.object, 1, |chars| chars.is(CardType::Creature) || chars.is(CardType::Planeswalker))?.is_empty() {
        g.lose_life(player, 5);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ENCHANTED_PLAYERS_UPKEEP,
        sacrifice_creature_or_planeswalker,
        "At the beginning of enchanted player's upkeep, that player sacrifices a creature or planeswalker of their choice. If the player can't, they lose 5 life.",
    )],
    enchant: Some(targets::PLAYER),
    ..oracle::CRUEL_REALITY
};
