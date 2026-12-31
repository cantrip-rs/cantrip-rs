use cantrip_api::*;
use cantrip_mechanics::{choose, select, targets};
use cantrip_oracle as oracle;

/// "Exile target creature. Put two loyalty counters on a planeswalker you control." (CR 608.2c, 122.1): the planeswalker is no
/// target but chosen as the spell resolves, and with none there is nothing to choose. One that can't have the counters put on it (a
/// planeswalker that is also a creature, with Solemnity) is no choice (CR 608.2d).
fn exile_then_two_loyalty_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    cantrip_mechanics::exile_target(g, item, 0);
    g.end_sentence();
    let walkers: Vec<ObjectId> = g
        .permanents_of(you)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Planeswalker) && !g.counters_banned(id, you, CounterKind::Loyalty))
        .collect();
    let rule = select::cards(select::exactly(1)).called("planeswalker");
    if let Some(&walker) = choose::select(g, you, item.object, Purpose::PutCounters(CounterKind::Loyalty, 2), walkers, rule)?.first() {
        g.add_counters(walker, CounterKind::Loyalty, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], exile_then_two_loyalty_counters),
    ..oracle::SETTLE_THE_SCORE
};
