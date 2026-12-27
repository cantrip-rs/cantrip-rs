use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Gain control of target creature with power 4 or less until end of turn. Untap that creature. It gains haste until end of turn."
/// (CR 613.1b, 611.2a, 702.10): the target is a creature whose power is 4 at most, so 5 or more is refused at the cast (CR 115.1). The
/// shared Act of Treason effect does the rest. Nothing at all if the target is no longer legal (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(targets::creature_with_power_at_most::<4>)], effects::gain_control_untap_haste_until_end_of_turn),
    ..oracle::WRANGLE
};
