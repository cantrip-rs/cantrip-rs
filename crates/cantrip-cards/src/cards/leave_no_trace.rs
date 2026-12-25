use cantrip_api::*;
use cantrip_mechanics::{radiance, targets};
use cantrip_oracle as oracle;

/// "Destroy target enchantment and each other enchantment that shares a color with it." (CR 701.8a): all at once.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let doomed = radiance::affected(g, item, CardType::Enchantment);
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::ENCHANTMENT], effect), ..oracle::LEAVE_NO_TRACE };
