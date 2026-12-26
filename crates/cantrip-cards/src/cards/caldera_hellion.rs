use cantrip_api::*;
use cantrip_mechanics::{devour, effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, it deals 3 damage to each creature." (CR 603.2, 120.3): every creature, this one included.
fn deal_3_to_each_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature(g, item, 3);
    Ok(())
}

/// "Devour 1" (CR 702.82a) and the enters trigger above. The damage is dealt as the trigger resolves, after devour has set
/// the counters, so a devoured creature is not on the battlefield to be hit.
pub static CARD: CardDef = CardDef {
    enters: Some(devour::creatures::<1>),
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        deal_3_to_each_creature,
        "When this creature enters, it deals 3 damage to each creature.",
    )],
    ..oracle::CALDERA_HELLION
};
