use cantrip_api::*;
use cantrip_mechanics::{radiance, targets};
use cantrip_oracle as oracle;

/// "Until end of turn, target creature and each other creature that shares a color with it gain 'This creature can't block.'" (CR
/// 509.1b): an ability each of them gains, so one that loses its abilities later this turn can block again (CR 613.1f).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    radiance::until_end_of_turn(g, item, EffectKind::AddKeywords(Keywords::of(&[Keyword::CantBlock])));
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::INCITE_HYSTERIA };
