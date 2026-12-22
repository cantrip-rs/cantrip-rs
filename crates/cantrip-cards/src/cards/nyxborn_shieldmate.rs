use cantrip_api::*;
use cantrip_mechanics::{attach, bestow, statics};
use cantrip_oracle as oracle;

/// Bestow {2}{W} (CR 702.103): as an Aura, the enchanted creature gets +1/+2 (CR 613.4c).
pub static BESTOWED: CardDef = bestow::bestowed(oracle::NYXBORN_SHIELDMATE);

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<1, 2>, "Enchanted creature gets +1/+2."),
    ],
    bestow: Some(&BESTOWED),
    bestow_cost: mana("{2}{W}"),
    ..oracle::NYXBORN_SHIELDMATE
};

pub static EXTRA: &[&CardDef] = &[&BESTOWED];
