use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Gain control of target creature until end of turn. Untap that creature. It gains haste until end of turn. Scry 1." (CR 613.1b,
/// 611.2a, 701.22, 702.10): the shared Act of Treason effect, then scry 1 for its controller. If the target is no longer legal the spell
/// does not resolve at all (CR 608.2b), so the scry does not happen either.
fn take_and_scry(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::gain_control_untap_haste(g, item).is_none() {
        return Ok(());
    }
    g.end_sentence();
    cantrip_mechanics::scry(g, item.controller, item.object, 1)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], take_and_scry), ..oracle::PORTENT_OF_BETRAYAL };
