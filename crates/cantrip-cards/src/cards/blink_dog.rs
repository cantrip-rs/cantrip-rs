use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Teleport \u{2014} {3}{W}: This creature phases out." "Teleport" is a flavor word with no rules meaning (CR 207.2d).
/// Phasing out (CR 702.26b) is the shared `this_phases_out`, the ability's source itself.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}{W}"), effects::this_phases_out, "Teleport \u{2014} {3}{W}: This creature phases out.")],
    ..oracle::BLINK_DOG
};
