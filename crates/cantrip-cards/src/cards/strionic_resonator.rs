use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Copy target triggered ability you control. You may choose new targets for the copy." (CR 707.10, 707.10c) Nothing if the
/// ability is no longer there (CR 608.2b).
fn copy_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.copy_ability(item.target(0), item.controller, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}").and(TAP),
        copy_it,
        "{2}, {T}: Copy target triggered ability you control. You may choose new targets for the copy.",
    )
    .targets(&[targets::YOUR_TRIGGERED_ABILITY])],
    ..oracle::STRIONIC_RESONATOR
};
