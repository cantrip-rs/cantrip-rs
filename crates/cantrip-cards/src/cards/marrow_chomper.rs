use cantrip_api::*;
use cantrip_mechanics::{devour, effects, triggers};
use cantrip_oracle as oracle;

/// "Devour 2" (CR 702.82a) and "When this creature enters, you gain 2 life for each creature it devoured." The count is the
/// sacrifices its devour made (`devour::devoured`), not its counters.
pub static CARD: CardDef = CardDef {
    enters: Some(devour::creatures::<2>),
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        gain_2_life_for_each_devoured,
        "When this creature enters, you gain 2 life for each creature it devoured.",
    )],
    ..oracle::MARROW_CHOMPER
};

fn gain_2_life_for_each_devoured(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let devoured = devour::devoured(&*g, item) as i32;
    effects::gain_life(g, item, 2 * devoured)
}
