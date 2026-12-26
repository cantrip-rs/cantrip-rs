use cantrip_api::*;
use cantrip_mechanics::{choose, effects, fading, select, targets, triggers};
use cantrip_oracle as oracle;

/// Fading 5 (CR 702.32a), "Remove a fade counter from this enchantment: Target opponent exiles a card from their hand.
/// Activate only as a sorcery" (CR 602.2, 118.3, 602.5d), and "When this enchantment leaves the battlefield, each player
/// returns to their hand all cards they own exiled with it" (CR 610.3a, 607.2a). The opponent chooses the card.
pub static CARD: CardDef = CardDef {
    enters: Some(fading::enters::<5>),
    abilities: &[
        ability(remove_counters(CounterKind::Fade, 1), target_opponent_exiles_a_card_from_hand, "Remove a fade counter from this enchantment: Target opponent exiles a card from their hand. Activate only as a sorcery.")
            .targets(&[targets::OPPONENT])
            .sorcery_speed(),
        fading::upkeep("At the beginning of your upkeep, remove a fade counter from Parallax Nexus. If you can't, sacrifice it."),
        triggered(triggers::THIS_LEAVES, effects::return_exiled_to_hand, "When this enchantment leaves the battlefield, each player returns to their hand all cards they own exiled with it."),
    ],
    ..oracle::PARALLAX_NEXUS
};

/// "Target opponent exiles a card from their hand" (CR 608.2d, 607.2a): the opponent chooses it (nothing is asked of an empty hand), and it
/// is exiled with this enchantment, for the leaves ability to return.
fn target_opponent_exiles_a_card_from_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let hand = g.state().zone(Zone::hand(opponent)).to_vec();
    let chosen = choose::select(g, opponent, item.object, Purpose::Exile, hand, select::cards(select::exactly(1)))?;
    g.exile_with(&chosen, g.linked(item), false);
    Ok(())
}
