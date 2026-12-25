use cantrip_api::*;
use cantrip_mechanics::{radiance, targets};
use cantrip_oracle as oracle;

/// "Target creature and each other creature that shares a color with it get +1/+1 until end of turn."
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    radiance::until_end_of_turn(g, item, EffectKind::Pump(1, 1));
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::WOJEK_SIREN };
