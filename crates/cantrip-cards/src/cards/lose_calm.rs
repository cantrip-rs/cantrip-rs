use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Gain control of target creature until end of turn. Untap that creature. It gains haste and menace until end of turn." (CR 613.1b,
/// 611.2a, 702.10, 702.111): both keywords by one effect. Nothing at all if the target is no longer legal (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(
        &[targets::CREATURE],
        effects::gain_control_untap_and_give_keywords_until_end_of_turn::<{ Keywords::of(&[Keyword::Haste, Keyword::Menace]).0 }>,
    ),
    ..oracle::LOSE_CALM
};
