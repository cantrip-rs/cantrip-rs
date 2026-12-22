use cantrip_api::*;
use cantrip_mechanics::{attach, bestow, statics};
use cantrip_oracle as oracle;

/// Bestow {4}{G} (CR 702.103): as an Aura, the enchanted creature gets +3/+1 (CR 613.4c).
pub static BESTOWED: CardDef = bestow::bestowed(oracle::NYXBORN_WOLF);

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<3, 1>, "Enchanted creature gets +3/+1."),
    ],
    bestow: Some(&BESTOWED),
    bestow_cost: mana("{4}{G}"),
    ..oracle::NYXBORN_WOLF
};

pub static EXTRA: &[&CardDef] = &[&BESTOWED];
