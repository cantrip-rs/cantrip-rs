use cantrip_api::*;
use cantrip_mechanics::triggers::ward;
use cantrip_oracle as oracle;

/// "Ward {4}" (CR 702.21a). Can't be countered, trample, haste and toxic 4 are in the content.
pub static CARD: CardDef = CardDef {
    abilities: &[ward::<4>("Ward {4} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {4}.)")],
    ..oracle::TYRRANAX_REX
};
