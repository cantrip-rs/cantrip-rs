use cantrip_api::*;
use cantrip_mechanics::{radiance, targets};
use cantrip_oracle as oracle;

/// "This creature deals 1 damage to target creature and each other creature that shares a color with it": itself too, if it does.
fn damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    radiance::deals_damage(g, item, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        damage,
        "Radiance \u{2014} {T}: This creature deals 1 damage to target creature and each other creature that shares a color with it.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::WOJEK_EMBERMAGE
};
