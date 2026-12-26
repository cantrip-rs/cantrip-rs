use cantrip_api::*;
use cantrip_mechanics::devour;
use cantrip_oracle as oracle;

/// "Devour 2" (CR 702.82a): as it enters, sacrifice any number of creatures; it enters with twice that many +1/+1 counters.
/// Convoke and flying come from the Oracle build.
pub static CARD: CardDef = CardDef {
    enters: Some(devour::creatures::<2>),
    ..oracle::FEASTER_OF_FOOLS
};
