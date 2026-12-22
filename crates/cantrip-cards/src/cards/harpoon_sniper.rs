use cantrip_api::*;
use cantrip_mechanics::{damage_target, permanents_with_subtype_you_control, targets};
use cantrip_oracle as oracle;

/// "This creature deals X damage to target attacking or blocking creature, where X is the number of Merfolk you control." (CR 608.2h,
/// 120.3): X is counted once, as the ability resolves, among the permanents its controller controls (CR 109.5). This creature is a
/// Merfolk and counts itself. The Merfolk word is read through the card's words (CR 612.2).
fn damage_for_each_merfolk_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let merfolk = g.words(item.object).subtype(Subtype::Merfolk);
    let x = permanents_with_subtype_you_control(g, item.controller, merfolk);
    damage_target(g, item, 0, x as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{W}").and(TAP),
        damage_for_each_merfolk_you_control,
        "{W}, {T}: This creature deals X damage to target attacking or blocking creature, where X is the number of Merfolk you control.",
    )
    .targets(&[targets::ATTACKING_OR_BLOCKING_CREATURE])],
    ..oracle::HARPOON_SNIPER
};
