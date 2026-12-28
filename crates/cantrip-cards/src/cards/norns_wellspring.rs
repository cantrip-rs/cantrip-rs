use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// Scry 1 (CR 701.22), then put an oil counter on this artifact (CR 122.1). A creature dies when it is put into a graveyard from
/// the battlefield (CR 700.4).
fn scry_one_and_put_oil_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::scry_one(g, item)?;
    g.add_counters(item.object, CounterKind::Oil, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::CREATURE_YOU_CONTROL_DIES,
            scry_one_and_put_oil_counter,
            "Whenever a creature you control dies, scry 1 and put an oil counter on this artifact.",
        ),
        // The {1}, {T}, and remove-two-oil-counters costs are paid as part of activating the ability (CR 602.2b); then the
        // ability draws a card (CR 121.1).
        ability(
            cost("{1}, {T}").and(remove_counters(CounterKind::Oil, 2)),
            effects::draw_a_card,
            "{1}, {T}, Remove two oil counters from this artifact: Draw a card.",
        ),
    ],
    ..oracle::NORNS_WELLSPRING
};
