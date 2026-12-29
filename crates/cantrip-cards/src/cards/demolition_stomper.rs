use cantrip_api::*;
use cantrip_mechanics::combat;
use cantrip_mechanics::crew::crew;
use cantrip_oracle as oracle;

/// "This Vehicle can't be blocked by creatures with power 2 or less" (CR 509.1b): a standing rule of the Vehicle, the same
/// `combat::power_two_or_less_cant_block` as Garenbrig Paladin's. Crew 5 (CR 702.122a).
pub static CARD: CardDef = CardDef {
    abilities: &[crew(5, "Crew 5 (Tap any number of creatures you control with total power 5 or more: This Vehicle becomes an artifact creature until end of turn.)")],
    block_rules: &[combat::power_two_or_less_cant_block],
    ..oracle::DEMOLITION_STOMPER
};
