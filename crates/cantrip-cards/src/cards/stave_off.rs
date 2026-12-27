use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gains protection from the color of your choice until end of turn." (CR 115.1, 702.16a, 611.2a): the target
/// may be any creature, not only one you control, and the color is chosen as the spell resolves (CR 608.2d).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gains_protection_from_chosen_color),
    ..oracle::STAVE_OFF
};
