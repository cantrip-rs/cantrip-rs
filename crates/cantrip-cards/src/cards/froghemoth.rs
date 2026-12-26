use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Exile up to that many target cards from their graveyard. Put a +1/+1 counter on this creature for each creature card exiled this
/// way. You gain 1 life for each noncreature card exiled this way" (CR 608.2b-c, 701.13a): the targets still legal are exiled together,
/// and only the cards that really were exiled are counted, by their types in exile. All the life is one gain (CR 119.3).
fn exile_and_grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let exiled = g.exile_all(&targets::legal_objects(g, item));
    let creatures = exiled.iter().filter(|&&card| g.chars(card).is(CardType::Creature)).count();
    g.end_sentence();
    g.add_counters(item.object, CounterKind::PlusOne, creatures as i32);
    g.end_sentence();
    g.gain_life(item.controller, (exiled.len() - creatures) as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        exile_and_grow,
        "Whenever this creature deals combat damage to a player, exile up to that many target cards from their graveyard. Put a +1/+1 counter on this creature for each creature card exiled this way. You gain 1 life for each noncreature card exiled this way.",
    )
    // "Up to that many": the damage dealt to that player.
    .targets(&[target(targets::card_in_that_players_graveyard).between(0, TargetSpec::COUNTED)])
    .counted_by_amount()],
    ..oracle::FROGHEMOTH
};
