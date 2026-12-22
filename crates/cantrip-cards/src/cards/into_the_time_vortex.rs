use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// Cascade is the keyword's own trigger. Rebound (CR 702.88a): cast from hand, the spell is exiled as it resolves, and
/// at the beginning of its controller's next upkeep it may be cast from exile without paying its mana cost. Each cast
/// is a cast, so cascade triggers again on the rebound cast. The spell has no effect of its own (its text is only the
/// two keywords), so it takes no spell line.
pub static CARD: CardDef = CardDef {
    abilities: &[triggers::CASCADE],
    rebound: true,
    ..oracle::INTO_THE_TIME_VORTEX
};
