use cantrip_api::*;
use cantrip_mechanics::bushido;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Protection from white" (CR 702.16a), printed.
    protection: ColorSet::of(Color::White),
    abilities: &[bushido::trigger::<1>("Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)")],
    ..oracle::HAND_OF_CRUELTY
};
