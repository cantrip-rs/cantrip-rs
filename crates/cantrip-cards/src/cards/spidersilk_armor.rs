use cantrip_api::*;
use cantrip_mechanics::statics::{have_reach, plus_pt, your_creatures};
use cantrip_oracle as oracle;

/// "Creatures you control get +0/+1 and have reach. (They can block creatures with flying.)" The reach part is a layer 6 static
/// (CR 613.1f, 702.17), and the toughness part a layer 7c static (CR 613.4c), both on the creatures its controller controls (CR 109.5).
/// Each applies at any moment (CR 611.3a), for as long as the Armor is on the battlefield (CR 611.3b).
pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, your_creatures, have_reach, "Creatures you control get +0/+1 and have reach. (They can block creatures with flying.)"),
        static_ability(Layer::PtModify, your_creatures, plus_pt::<0, 1>, "Creatures you control get +0/+1 and have reach. (They can block creatures with flying.)")
            .continues(),
    ],
    ..oracle::SPIDERSILK_ARMOR
};
