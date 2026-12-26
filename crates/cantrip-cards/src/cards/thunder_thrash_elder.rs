use cantrip_api::*;
use cantrip_mechanics::devour;
use cantrip_oracle as oracle;

/// "Devour 3 (As this creature enters, you may sacrifice any number of creatures. It enters with three times that many
/// +1/+1 counters on it.)" (CR 702.82a).
pub static CARD: CardDef = CardDef {
    enters: Some(devour::creatures::<3>),
    ..oracle::THUNDER_THRASH_ELDER
};
