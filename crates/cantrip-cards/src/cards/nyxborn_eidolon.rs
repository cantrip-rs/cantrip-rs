use cantrip_api::*;
use cantrip_mechanics::{attach, bestow, statics};
use cantrip_oracle as oracle;

/// Bestow {4}{B} (CR 702.103): as an Aura, the enchanted creature gets +2/+1 (CR 613.4c).
pub static BESTOWED: CardDef = bestow::bestowed(oracle::NYXBORN_EIDOLON);

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<2, 1>, "Enchanted creature gets +2/+1."),
    ],
    bestow: Some(&BESTOWED),
    bestow_cost: mana("{4}{B}"),
    ..oracle::NYXBORN_EIDOLON
};

pub static EXTRA: &[&CardDef] = &[&BESTOWED];
