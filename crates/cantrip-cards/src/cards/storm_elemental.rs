use cantrip_api::*;
use cantrip_mechanics::{library, pump, targets};
use cantrip_oracle as oracle;

fn tap_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.tap(creature);
    Ok(())
}

/// "If the exiled card is a snow land, this creature gets +1/+1 until end of turn" (CR 608.2h, 205.4g): the card this activation's cost
/// exiled (`Query::cost_objects`), as it is in exile or as it last was there.
fn grow_if_a_snow_land_was_exiled(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let snow_land = g.cost_objects(item).iter().any(|&card| g.chars(card).supertypes.snow && g.chars(card).is(CardType::Land));
    if snow_land {
        pump(g, item.object, item.object, 1, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{U}").and(library::exile_top_cost(1)), tap_it, "{U}, Exile the top card of your library: Tap target creature with flying.")
            .targets(&[targets::CREATURE_WITH_FLYING]),
        ability(
            cost("{U}").and(library::exile_top_cost(1)),
            grow_if_a_snow_land_was_exiled,
            "{U}, Exile the top card of your library: If the exiled card is a snow land, this creature gets +1/+1 until end of turn.",
        ),
    ],
    ..oracle::STORM_ELEMENTAL
};
