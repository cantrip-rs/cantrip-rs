use cantrip_api::*;
use cantrip_mechanics::{effects, targets, untap};
use cantrip_oracle as oracle;

/// Counter target noncreature spell. Untap up to three lands. The spell is countered only while it is still a legal
/// target; with no legal target the whole spell does nothing and the lands stay tapped (CR 608.2b). A target that can't
/// be countered is still a legal target, so the lands are untapped either way. The lands are chosen as the spell
/// resolves, not targeted (CR 115.10, 115.10a), and untapped (CR 701.26b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counter_first_target(g, item)?;
    untap::up_to_lands(g, item.object, item.controller, 3)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::NONCREATURE_SPELL], effect), ..oracle::UNWIND };
