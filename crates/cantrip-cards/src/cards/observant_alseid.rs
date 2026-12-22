use cantrip_api::*;
use cantrip_mechanics::{attach, bestow, statics};
use cantrip_oracle as oracle;

/// Bestow {4}{W} (CR 702.103): as an Aura, the enchanted creature gets +2/+2 (CR 613.4c) and has vigilance (CR 613.1f).
pub static BESTOWED: CardDef = bestow::bestowed(oracle::OBSERVANT_ALSEID);

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<2, 2>, "Enchanted creature gets +2/+2."),
        static_ability(Layer::Ability, attach::attached_object, statics::have_vigilance, "Enchanted creature has vigilance."),
    ],
    bestow: Some(&BESTOWED),
    bestow_cost: mana("{4}{W}"),
    ..oracle::OBSERVANT_ALSEID
};

pub static EXTRA: &[&CardDef] = &[&BESTOWED];
