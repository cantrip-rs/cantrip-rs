use cantrip_api::*;
use cantrip_mechanics::{choose, targets, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of enchanted player's upkeep, this Aura deals 1 damage to that player or a planeswalker that player controls"
/// (CR 503.1a, 120.3, 608.2d): not a target, so the ability's controller chooses as it resolves, between that player and each
/// planeswalker that player controls. With no planeswalker to choose there is nothing to ask: the player takes the damage.
fn one_damage_to_player_or_their_planeswalker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let planeswalkers: Vec<Target> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.controller(id) == player && g.chars(id).is(CardType::Planeswalker))
        .map(Target::Object)
        .collect();
    if planeswalkers.is_empty() {
        g.damage(item.object, Target::Player(player), 1);
        return Ok(());
    }
    let mut candidates = vec![Target::Player(player)];
    candidates.extend(planeswalkers);
    if let Some(chosen) = choose::one_target(g, item.controller, item.object, candidates, "Deal 1 damage to")? {
        g.damage(item.object, chosen, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ENCHANTED_PLAYERS_UPKEEP,
        one_damage_to_player_or_their_planeswalker,
        "At the beginning of enchanted player's upkeep, this Aura deals 1 damage to that player or a planeswalker that player controls.",
    )],
    enchant: Some(targets::PLAYER),
    ..oracle::CURSE_OF_THE_PIERCED_HEART
};
