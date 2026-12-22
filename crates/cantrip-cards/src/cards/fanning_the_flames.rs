use cantrip_api::*;
use cantrip_mechanics::replacements::BUYBACK;
use cantrip_mechanics::{damage_target, targets};
use cantrip_oracle as oracle;

/// "Fanning the Flames deals X damage to any target" (CR 107.3a, 120.3).
fn x_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_target(g, item, 0, item.x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{3}")),
    replacements: &[BUYBACK],
    spell: spell(&[targets::ANY], x_damage),
    ..oracle::FANNING_THE_FLAMES
};
