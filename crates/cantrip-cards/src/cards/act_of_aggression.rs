use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Gain control of target creature an opponent controls until end of turn. Untap that creature. It gains haste until end of
/// turn." (CR 613.1b, 611.2a, 702.10): the shared Act of Treason effect, the target an opponent's creature only (the caster's own
/// creature is refused by the filter, CR 115.1). Nothing if the target is no longer legal (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_AN_OPPONENT_CONTROLS], effects::gain_control_untap_haste_until_end_of_turn),
    ..oracle::ACT_OF_AGGRESSION
};
