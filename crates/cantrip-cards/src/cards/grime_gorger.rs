use cantrip_api::*;
use cantrip_mechanics::{choose, triggers};
use cantrip_oracle as oracle;

/// "Exile up to one card of each card type from defending player's graveyard. Put a +1/+1 counter on this creature for each card exiled
/// this way." (CR 508.5, 608.2d): the cards are chosen as the ability resolves, and only those that were exiled are counted.
fn exile_one_of_each_type_and_grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(defending) = g.defending_player(item.object) else { return Ok(()) };
    let graveyard: Vec<ObjectId> = g.state().graveyard_cards(defending).collect();
    let chosen = choose::one_of_each_card_type(g, item.controller, item.object, Purpose::Exile, &graveyard)?;
    let exiled = g.exile_all(&chosen).len() as i32;
    g.add_counters(item.object, CounterKind::PlusOne, exiled);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        exile_one_of_each_type_and_grow,
        "Whenever this creature attacks, exile up to one card of each card type from defending player's graveyard. Put a +1/+1 counter on this creature for each card exiled this way.",
    )],
    ..oracle::GRIME_GORGER
};
