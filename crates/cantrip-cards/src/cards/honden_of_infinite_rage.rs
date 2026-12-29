use cantrip_api::*;
use cantrip_mechanics::{damage_target, permanents_with_subtype_you_control, targets, triggers};
use cantrip_oracle as oracle;

/// "This enchantment deals damage to any target equal to the number of Shrines you control." (CR 608.2h, 120.3): counted as
/// the ability resolves.
fn damage_for_shrines(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let shrine = g.words(item.object).subtype(Subtype::Shrine);
    let x = permanents_with_subtype_you_control(g, item.controller, shrine) as u32;
    damage_target(g, item, 0, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        damage_for_shrines,
        "At the beginning of your upkeep, Honden of Infinite Rage deals damage to any target equal to the number of Shrines you control.",
    )
    .targets(&[targets::ANY])],
    ..oracle::HONDEN_OF_INFINITE_RAGE
};
