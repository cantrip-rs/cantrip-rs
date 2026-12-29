use cantrip_api::*;
use cantrip_mechanics::{domain, pump};
use cantrip_oracle as oracle;

/// "Domain \u{2014} {3}: This creature gets +1/+0 until end of turn for each basic land type among lands you control." (CR 611.2a, 305.6).
fn this_gets_plus_one_zero_per_type(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = domain::count(g, item.controller) as i32;
    pump(g, item.object, item.object, n, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}"),
        this_gets_plus_one_zero_per_type,
        "Domain \u{2014} {3}: This creature gets +1/+0 until end of turn for each basic land type among lands you control.",
    )],
    ..oracle::WANDERING_GOBLINS
};
