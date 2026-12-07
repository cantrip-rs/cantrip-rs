use cantrip_api::*;
use cantrip_mechanics::{targets, untapped_creature_you_control};
use cantrip_oracle as oracle;

/// "Copy target triggered ability you control. You may choose new targets for the copy." (CR 707.10, 707.10c) Nothing if the
/// ability is no longer there (CR 608.2b).
fn copy_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.copy_ability(item.target(0), item.controller, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        Cost::tap_untapped(2, untapped_creature_you_control),
        copy_it,
        "Tap two untapped creatures you control: Copy target triggered ability you control. You may choose new targets for the copy. Activate only once each turn.",
    )
    .targets(&[targets::YOUR_TRIGGERED_ABILITY])
    .once_each_turn()],
    ..oracle::KIROL_ATTENTIVE_FIRST_YEAR
};
