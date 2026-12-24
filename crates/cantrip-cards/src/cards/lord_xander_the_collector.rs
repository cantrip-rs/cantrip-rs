use cantrip_api::*;
use cantrip_mechanics::triggers::{THIS_ATTACKS, THIS_DIES, THIS_ENTERS};
use cantrip_mechanics::{choose_from_hand, half_chosen_to_sacrifice, targets};
use cantrip_oracle as oracle;

/// "Target opponent discards half the cards in their hand, rounded down" (CR 701.9, 107.1a): half of the hand they have as this
/// resolves, chosen by them and discarded together.
fn target_opponent_discards_half(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let half = g.state().zone(Zone::hand(opponent)).len() as u32 / 2;
    let chosen = choose_from_hand(g, opponent, item.object, half)?;
    g.discard_together(&chosen);
    Ok(())
}

/// "Defending player mills half their library, rounded down" (CR 508.5, 701.17a, 107.1a): half of the library as this resolves.
fn defending_player_mills_half(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(defending) = g.defending_player(item.object) else { return Ok(()) };
    let half = g.state().zone(Zone::library(defending)).len() as u32 / 2;
    g.mill(defending, half);
    Ok(())
}

/// "Target opponent sacrifices half the nonland permanents they control of their choice, rounded down" (CR 701.21a, 107.1a).
fn target_opponent_sacrifices_half(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let nonlands = g.permanents_of(opponent).into_iter().filter(|&id| !g.chars(id).is(CardType::Land)).collect();
    let chosen = half_chosen_to_sacrifice(g, opponent, item.object, nonlands, false)?;
    g.sacrifice(opponent, &chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            target_opponent_discards_half,
            "When Lord Xander enters, target opponent discards half the cards in their hand, rounded down.",
        )
        .targets(&[targets::OPPONENT]),
        triggered(THIS_ATTACKS, defending_player_mills_half, "Whenever Lord Xander attacks, defending player mills half their library, rounded down."),
        triggered(
            THIS_DIES,
            target_opponent_sacrifices_half,
            "When Lord Xander dies, target opponent sacrifices half the nonland permanents they control of their choice, rounded down.",
        )
        .targets(&[targets::OPPONENT]),
    ],
    ..oracle::LORD_XANDER_THE_COLLECTOR
};
