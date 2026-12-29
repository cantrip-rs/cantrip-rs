use cantrip_api::*;
use cantrip_mechanics::{domain, pump, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +1/+1 until end of turn for each basic land type among lands you control": the types are counted once, as this resolves, for its controller (CR 305.6, 608.2h).
fn gets_plus_one_plus_one_for_each_type(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = domain::count(g, item.controller) as i32;
    if let Some(creature) = targets::object(g, item, 0) {
        pump(g, item.object, creature, n, n);
    }
    Ok(())
}

/// "Domain \u{2014} {3}, {T}: Target creature gets +1/+1 until end of turn for each basic land type among lands you control." (CR 602.1, 611.2a, 305.6).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}").and(TAP),
        gets_plus_one_plus_one_for_each_type,
        "Domain \u{2014} {3}, {T}: Target creature gets +1/+1 until end of turn for each basic land type among lands you control.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::POWER_ARMOR
};
