use cantrip_api::*;
use cantrip_mechanics::{attach, bestow, statics};
use cantrip_oracle as oracle;

/// Bestow {5}{U}{U} (CR 702.103): as an Aura, the enchanted creature gets +1/+1 (CR 613.4c) and has flying (CR 613.1f), and "You
/// control enchanted creature." (CR 613.1b, 611.3a): the Aura's controller controls the creature it is attached to, for as long as it
/// is attached.
pub static BESTOWED: CardDef = bestow::bestowed(oracle::HYPNOTIC_SIREN);

pub static CARD: CardDef = CardDef {
    statics: &[
        control_changing(attach::attached_object, "You control enchanted creature."),
        static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<1, 1>, "Enchanted creature gets +1/+1."),
        static_ability(Layer::Ability, attach::attached_object, statics::have_flying, "Enchanted creature has flying."),
    ],
    bestow: Some(&BESTOWED),
    bestow_cost: mana("{5}{U}{U}"),
    ..oracle::HYPNOTIC_SIREN
};

pub static EXTRA: &[&CardDef] = &[&BESTOWED];
