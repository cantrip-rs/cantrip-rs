use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::scry;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "{2}{R}, Sacrifice this enchantment: Scry 2." (CR 608.2).
fn scry_2(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    scry(g, item.controller, item.object, 2)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // The target is chosen as the trigger goes on the stack (CR 603.3d); the enchantment deals the damage (CR 120.3).
        triggered(triggers::THIS_ENTERS, effects::damage_first_target::<2>, "When this enchantment enters, it deals 2 damage to any target.")
            .targets(&[targets::ANY]),
        ability(
            cost("{2}{R}").and(SACRIFICE_THIS),
            scry_2,
            "{2}{R}, Sacrifice this enchantment: Scry 2.",
        ),
    ],
    ..oracle::OMEN_OF_THE_FORGE
};
