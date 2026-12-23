use cantrip_api::*;
use cantrip_mechanics::{effects::gain_control_untap_haste, goad, targets};
use cantrip_oracle as oracle;

/// "Until end of turn, gain control of target creature and it gains haste. Untap and goad that creature." (CR 613.1b, 611.2a,
/// 701.15a, 702.10): the control ends at the end of this turn, while the goad runs until the caster's next turn. A target that is
/// no longer legal does nothing (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = gain_control_untap_haste(g, item) {
        g.end_sentence();
        goad::goad(g, item, creature);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::BESMIRCH };
