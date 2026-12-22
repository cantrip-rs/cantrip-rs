use cantrip_api::*;
use cantrip_mechanics::{history::card_exiled_as_costs_mana_value, targets::filters};
use cantrip_oracle as oracle;

/// "Put X +0/+1 counters on this creature, where X is the exiled card's mana value" (CR 122.1, 608.2h, 202.3e): the creature card the
/// cost exiled supplies X, even if it has since left exile.
fn resolve(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let value = card_exiled_as_costs_mana_value(&*g, item, CostPart(0));
    g.add_counters(item.object, CounterKind::Plus0Plus1, value as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        exile_from_graveyard_of(1, filters::creature),
        resolve,
        "Exile a creature card from your graveyard: Put X +0/+1 counters on this creature, where X is the exiled card's mana value.",
    )],
    ..oracle::NECROPOLIS
};
