use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Gain control of target creature until end of turn. Untap that creature. It gets +X/+0 and gains haste until end of turn." (CR 613.1b,
/// 611.2a, 107.3a, 702.10): X is the X announced for the spell. The pump and the haste are one instruction. Nothing at all if the
/// target is no longer legal (CR 608.2b).
fn take_and_pump_by_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::gain_control_untap_pump_and_haste(g, item, i32::try_from(item.x).unwrap_or(i32::MAX));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], take_and_pump_by_x),
    ..oracle::UNWILLING_RECRUIT
};
