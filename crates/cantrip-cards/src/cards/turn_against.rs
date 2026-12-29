use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, targets};
use cantrip_oracle as oracle;

/// "Gain control of target creature until end of turn. Untap that creature. It gains haste until end of turn." (CR 613.1b, 611.2a,
/// 702.10): any creature, one its caster already controls too; nothing if the target is no longer legal (CR 608.2b).
pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    spell: spell(&[targets::CREATURE], effects::gain_control_untap_haste_until_end_of_turn),
    ..oracle::TURN_AGAINST
};
