use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Put one, two, or three target creature cards from graveyards onto the battlefield under your control. Each of them enters
/// with an additional -1/-1 counter on it." (CR 110.2a, 122.6, 608.2b): the cards still legal targets enter together, under the
/// spell's controller, each with the counter as it enters.
fn return_them_weakened(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards: Vec<(ObjectId, PlayerId, bool)> = targets::legal_objects(g, item).into_iter().map(|card| (card, item.controller, false)).collect();
    g.put_all_onto_battlefield_with_counters(&cards, &[(CounterKind::MinusOne, 1)])?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_A_GRAVEYARD.between(1, 3)], return_them_weakened),
    ..oracle::ABERRANT_RETURN
};
