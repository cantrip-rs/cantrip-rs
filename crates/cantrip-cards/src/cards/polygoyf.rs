use cantrip_api::*;
use cantrip_mechanics::{goyf, myriad};
use cantrip_oracle as oracle;

/// Trample is printed in the keywords; the Lhurgoyf size is the same characteristic-defining ability as Tarmogoyf's (CR 604.3,
/// 205.2a), and myriad (CR 702.116a) is the shared myriad helper.
pub static CARD: CardDef = CardDef {
    statics: &[goyf::SIZE],
    abilities: &[myriad::TRIGGER],
    delayed: &[myriad::EXILE],
    ..oracle::POLYGOYF
};
