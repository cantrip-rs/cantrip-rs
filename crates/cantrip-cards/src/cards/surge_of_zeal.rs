use cantrip_api::*;
use cantrip_mechanics::{radiance, targets};
use cantrip_oracle as oracle;

/// "Target creature and each other creature that shares a color with it gain haste until end of turn."
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    radiance::until_end_of_turn(g, item, EffectKind::AddKeywords(Keywords::of(&[Keyword::Haste])));
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::SURGE_OF_ZEAL };
