use cantrip_api::*;
use cantrip_mechanics::devour;
use cantrip_oracle as oracle;

/// "Devour 2 (As this creature enters, you may sacrifice any number of creatures. It enters with twice that many +1/+1
/// counters on it.)" (CR 702.82a). Flying and haste are Oracle keywords.
pub static CARD: CardDef = CardDef {
    enters: Some(devour::creatures::<2>),
    ..oracle::PREDATOR_DRAGON
};
