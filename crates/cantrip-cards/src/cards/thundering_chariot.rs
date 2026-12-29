use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_oracle as oracle;

/// First strike, trample and haste are keywords on the card (CR 702.7, 702.19, 702.10). Crew 1 (CR 702.122a): tapping a creature
/// of power 1 or more makes it an artifact creature until end of turn.
pub static CARD: CardDef = CardDef {
    abilities: &[crew(1, "Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)")],
    ..oracle::THUNDERING_CHARIOT
};
