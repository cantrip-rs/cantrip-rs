use cantrip_api::*;
use cantrip_mechanics::{pump, sunburst, targets};
use cantrip_oracle as oracle;

/// "Target creature gets -X/-X until end of turn." (CR 611.2a): X is the number of counters removed as the cost, and it is the
/// ability's X (CR 602.2b).
fn target_creature_gets_minus_x_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = targets::object(g, item, 0) {
        let x = item.x as i32;
        pump(g, item.object, creature, -x, -x);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(sunburst::enters),
    abilities: &[ability(
        TAP.and(remove_any_number_of_counters(CounterKind::Charge)),
        target_creature_gets_minus_x_x,
        "{T}, Remove X charge counters from this artifact: Target creature gets -X/-X until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::INFUSED_ARROWS
};
