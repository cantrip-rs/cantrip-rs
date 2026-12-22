use cantrip_api::*;
use cantrip_mechanics::{attach, bestow, statics};
use cantrip_oracle as oracle;

/// Bestow {6}{R} (CR 702.103): as an Aura, the enchanted creature gets +3/+3 (CR 613.4c) and has menace (CR 613.1f).
pub static BESTOWED: CardDef = bestow::bestowed(oracle::PURPHOROSS_EMISSARY);

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<3, 3>, "Enchanted creature gets +3/+3."),
        static_ability(Layer::Ability, attach::attached_object, statics::have_menace, "Enchanted creature has menace."),
    ],
    bestow: Some(&BESTOWED),
    bestow_cost: mana("{6}{R}"),
    ..oracle::PURPHOROSS_EMISSARY
};

pub static EXTRA: &[&CardDef] = &[&BESTOWED];
