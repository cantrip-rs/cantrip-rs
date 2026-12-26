use cantrip_api::*;
use cantrip_mechanics::devour;
use cantrip_oracle as oracle;

/// "Devour 1 (As this creature enters, you may sacrifice any number of creatures. It enters with that many +1/+1 counters on it.)"
/// (CR 702.82a). The flash is the Oracle keyword.
pub static CARD: CardDef = CardDef {
    enters: Some(devour::creatures::<1>),
    ..oracle::GLUTTONOUS_SLIME
};
