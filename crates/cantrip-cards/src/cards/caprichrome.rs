use cantrip_api::*;
use cantrip_mechanics::devour;
use cantrip_oracle as oracle;

/// "Devour artifact 1 (As this creature enters, you may sacrifice any number of artifacts. It enters with that many +1/+1
/// counters on it.)" (CR 702.82c). Flash and vigilance are Oracle keywords.
pub static CARD: CardDef = CardDef {
    enters: Some(devour::artifacts::<1>),
    ..oracle::CAPRICHROME
};
