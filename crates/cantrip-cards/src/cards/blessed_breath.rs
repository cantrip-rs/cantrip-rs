use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature you control gains protection from the color of your choice until end of turn" (CR 702.16a, 611.2a): the
/// color is chosen as the text is carried out (CR 608.2d), and not at all with the creature no longer a legal target (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL], effects::target_creature_you_control_gains_protection_from_chosen_color),
    splice: Some(Splice::onto_arcane(cost("{W}"))),
    ..oracle::BLESSED_BREATH
};
