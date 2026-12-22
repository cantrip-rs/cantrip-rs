use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::scry;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "{2}{B}, Sacrifice this enchantment: Scry 2." (CR 608.2).
fn scry_2(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    scry(g, item.controller, item.object, 2)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
        triggers::THIS_ENTERS,
        effects::return_first_target_to_hand,
        "When this enchantment enters, return target creature card from your graveyard to your hand.",
    )
    .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD]),
        ability(
            cost("{2}{B}").and(SACRIFICE_THIS),
            scry_2,
            "{2}{B}, Sacrifice this enchantment: Scry 2.",
        ),
    ],
    ..oracle::OMEN_OF_THE_DEAD
};
