use cantrip_api::*;
use cantrip_mechanics::statics::{have_trample, itself_with_metalcraft, plus_pt};
use cantrip_oracle as oracle;

const TEXT: &str = "Metalcraft \u{2014} As long as you control three or more artifacts, this creature gets +4/+4 and has trample.";

/// Metalcraft (CR 207.2c) on a creature's own static abilities: "As long as you control three or more artifacts, this creature
/// gets +4/+4 and has trample" (CR 613.1f, 613.4c, 702.19). It is one effect in two
/// layers: the ability first, then the power and toughness on the same creature (CR 613.6).
pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, itself_with_metalcraft, have_trample, TEXT),
        static_ability(Layer::PtModify, itself_with_metalcraft, plus_pt::<4, 4>, TEXT).continues(),
    ],
    ..oracle::EZURIS_BRIGADE
};
