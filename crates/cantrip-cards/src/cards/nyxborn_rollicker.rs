use cantrip_api::*;
use cantrip_mechanics::{attach, bestow, statics};
use cantrip_oracle as oracle;

/// Bestow {1}{R} (CR 702.103): as an Aura, the enchanted creature gets +1/+1 (CR 613.4c).
pub static BESTOWED: CardDef = bestow::bestowed(oracle::NYXBORN_ROLLICKER);

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<1, 1>, "Enchanted creature gets +1/+1."),
    ],
    bestow: Some(&BESTOWED),
    bestow_cost: mana("{1}{R}"),
    ..oracle::NYXBORN_ROLLICKER
};

pub static EXTRA: &[&CardDef] = &[&BESTOWED];
