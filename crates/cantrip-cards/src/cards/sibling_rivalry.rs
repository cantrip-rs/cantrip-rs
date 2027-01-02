use cantrip_api::*;
use cantrip_mechanics::{effects::gain_control_untap_haste, targets, tokens};
use cantrip_oracle as oracle;

/// "Gain control of target artifact or creature until end of turn. Untap it. It gains haste until end of turn." (CR 613.1b,
/// 611.2a, 702.10), then "Create a tapped Powerstone token." (CR 111.10h, 701.7). If the target is no longer legal the spell
/// does nothing at all (CR 608.2b), so no Powerstone is made either.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if gain_control_untap_haste(g, item).is_none() {
        return Ok(());
    }
    g.end_sentence();
    tokens::create_tapped_powerstone(g, item.controller)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_OR_CREATURE], effect),
    ..oracle::SIBLING_RIVALRY
};

pub static EXTRA: &[&CardDef] = &[&tokens::POWERSTONE];
