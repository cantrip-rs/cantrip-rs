use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{U}: Mill a card. If a land card was milled this way, this creature can't be blocked this turn." (CR 701.17a, 611.2a,
/// 509.1b): the land check reads the card as it lands in the graveyard, and the effect lasts until end of turn.
fn mill_then_unblockable_if_a_land_was_milled(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let milled = g.mill(item.controller, 1);
    g.end_sentence();
    if milled.iter().any(|&card| g.chars(card).is(CardType::Land)) {
        effects::this_cant_be_blocked_this_turn(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{U}"), mill_then_unblockable_if_a_land_was_milled, "{U}: Mill a card. If a land card was milled this way, this creature can't be blocked this turn.")],
    ..oracle::SAPRAZZAN_BREAKER
};
