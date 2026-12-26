use cantrip_api::*;
use cantrip_mechanics::{damage_target, devour, targets, triggers};
use cantrip_oracle as oracle;

/// "Devour 1" (CR 702.82a) and "When this creature enters, it deals damage to any target equal to twice the number of Goblins it
/// devoured." The count is the Goblins among the sacrifices its devour made (`devour::devoured_subtype`).
pub static CARD: CardDef = CardDef {
    enters: Some(devour::creatures::<1>),
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        deal_twice_the_goblins_devoured,
        "When this creature enters, it deals damage to any target equal to twice the number of Goblins it devoured.",
    )
    .targets(&[targets::ANY])],
    ..oracle::VORACIOUS_DRAGON
};

fn deal_twice_the_goblins_devoured(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    // "Goblins" is a word of the rules text, read through the Dragon's own words so a text-changing effect changes it (CR 612).
    let goblin = g.words(item.object).subtype(Subtype::Goblin);
    let goblins = devour::devoured_subtype(&*g, item, goblin);
    damage_target(g, item, 0, 2 * goblins);
    Ok(())
}
