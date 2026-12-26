use cantrip_api::*;
use cantrip_mechanics::{devour, effects, triggers};
use cantrip_oracle as oracle;

/// "Devour 1" (CR 702.82a) and "When this creature enters, draw a card for each creature it devoured."
pub static CARD: CardDef = CardDef {
    enters: Some(devour::creatures::<1>),
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        draw_a_card_for_each_devoured,
        "When this creature enters, draw a card for each creature it devoured.",
    )],
    ..oracle::SKULLMULCHER
};

fn draw_a_card_for_each_devoured(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let devoured = devour::devoured(&*g, item);
    effects::draw(g, item, devoured)
}
