use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// Exalted is the keyword's own trigger (CR 702.83a), as is cascade (CR 702.85a): an enchantment spell with cascade
/// has no spell effect of its own, so it takes no spell line.
pub static CARD: CardDef = CardDef {
    abilities: &[triggers::EXALTED, triggers::CASCADE],
    ..oracle::ARDENT_PLEA
};
