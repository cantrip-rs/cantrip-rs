use cantrip_api::*;
use cantrip_mechanics::{radiance, targets};
use cantrip_oracle as oracle;

/// "Cleansing Beam deals 2 damage to target creature and each other creature that shares a color with it."
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    radiance::deals_damage(g, item, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::CLEANSING_BEAM };
