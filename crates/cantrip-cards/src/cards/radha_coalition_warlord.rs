use cantrip_api::*;
use cantrip_mechanics::{domain, pump, targets, triggers::THIS_BECOMES_TAPPED};
use cantrip_oracle as oracle;

/// "Another target creature you control gets +X/+X until end of turn, where X is the number of basic land types among lands you control": the types are counted once, as this resolves, for its controller (CR 305.6, 608.2h).
fn gets_plus_one_plus_one_for_each_type(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = domain::count(g, item.controller) as i32;
    if let Some(creature) = targets::object(g, item, 0) {
        pump(g, item.object, creature, n, n);
    }
    Ok(())
}

/// "Domain \u{2014} Whenever Radha becomes tapped, another target creature you control gets +X/+X until end of turn, where X is the number of
/// basic land types among lands you control." (CR 603.2, 611.2a, 305.6): X is counted as the trigger resolves, for its controller.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_BECOMES_TAPPED,
        gets_plus_one_plus_one_for_each_type,
        "Domain \u{2014} Whenever Radha becomes tapped, another target creature you control gets +X/+X until end of turn, where X is the number of basic land types among lands you control.",
    )
    .targets(&[targets::OTHER_CREATURE_YOU_CONTROL])],
    ..oracle::RADHA_COALITION_WARLORD
};
