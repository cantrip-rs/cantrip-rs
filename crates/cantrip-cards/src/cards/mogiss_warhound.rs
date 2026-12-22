use cantrip_api::*;
use cantrip_mechanics::{attach, bestow, statics};
use cantrip_oracle as oracle;

/// Bestow {2}{R} (CR 702.103): as an Aura, the enchanted creature gets +2/+2 (CR 613.4c) and attacks each combat if able (CR 508.1d),
/// a rule of the Aura's and no ability the creature has (CR 613.11).
pub static BESTOWED: CardDef = bestow::bestowed(oracle::MOGISS_WARHOUND);

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, statics::itself, statics::attacks_each_combat_if_able, "This creature attacks each combat if able."),
        static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<2, 2>, "Enchanted creature gets +2/+2."),
    ],
    attack_requirements: &[attach::attached_to_it],
    bestow: Some(&BESTOWED),
    bestow_cost: mana("{2}{R}"),
    ..oracle::MOGISS_WARHOUND
};

pub static EXTRA: &[&CardDef] = &[&BESTOWED];
