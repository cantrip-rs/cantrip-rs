use cantrip_api::*;
use cantrip_mechanics::{destroy_target, effects, targets};
use cantrip_oracle as oracle;

/// −3: "Destroy target creature. Its controller loses 2 life." (CR 701.8, 608.2h): the controller it had as it left the battlefield, or
/// has now if it wasn't destroyed; with the target illegal the ability doesn't resolve, and no life is lost (CR 608.2b).
fn destroy_and_drain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    destroy_target(g, item, 0);
    g.end_sentence();
    g.lose_life(g.controller(creature), 2);
    Ok(())
}

/// −7: "Target opponent loses 2 life for each creature card in their graveyard." (CR 119.3, 608.2h): counted as this resolves, and lost
/// as one event.
fn drain_for_their_dead(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let creatures = g.state().graveyard_cards(player).filter(|&card| g.chars(card).is(CardType::Creature)).count();
    g.lose_life(player, 2 * creatures as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), effects::return_first_target_to_hand, "+1: Return up to one target creature card from your graveyard to your hand.")
            .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD.optional()]),
        ability(loyalty(-3), destroy_and_drain, "\u{2212}3: Destroy target creature. Its controller loses 2 life.").targets(&[targets::CREATURE]),
        ability(loyalty(-7), drain_for_their_dead, "\u{2212}7: Target opponent loses 2 life for each creature card in their graveyard.")
            .targets(&[targets::OPPONENT]),
    ],
    ..oracle::LILIANA_DEATH_MAGE
};
