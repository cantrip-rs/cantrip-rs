use cantrip_api::*;
use cantrip_mechanics::{effects::gain_control_untap_haste, targets};
use cantrip_oracle as oracle;

/// "Untap target permanent and gain control of it until end of turn. It gains haste until end of turn." (CR 613.1b, 611.2a,
/// 702.10): any permanent; the haste matters only to a creature (CR 302.6). Nothing if the target is no longer legal (CR 608.2b).
/// Split second (CR 702.61a).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    gain_control_untap_haste(g, item);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::SplitSecond]),
    spell: spell(&[targets::PERMANENT], effect),
    ..oracle::WORD_OF_SEIZING
};
