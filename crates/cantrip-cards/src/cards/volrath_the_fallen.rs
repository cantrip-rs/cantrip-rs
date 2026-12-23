use cantrip_api::*;
use cantrip_mechanics::{pump, targets::filters};
use cantrip_oracle as oracle;

/// "{1}{B}, Discard a creature card: Volrath gets +X/+X until end of turn, where X is the discarded card's mana value." The discarded
/// card's mana value is as it last existed (CR 608.2h), read from the card the cost discarded.
fn this_gets_plus_x_x_for_the_discarded_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.cost_objects(item).first().map_or(0, |&card| g.mana_value(card) as i32);
    pump(g, item.object, item.object, x, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{B}").and(discard(1, filters::creature)),
        this_gets_plus_x_x_for_the_discarded_card,
        "{1}{B}, Discard a creature card: Volrath gets +X/+X until end of turn, where X is the discarded card's mana value.",
    )],
    ..oracle::VOLRATH_THE_FALLEN
};
