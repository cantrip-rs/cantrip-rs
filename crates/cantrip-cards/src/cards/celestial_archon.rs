use cantrip_api::*;
use cantrip_mechanics::{attach, bestow, statics};
use cantrip_oracle as oracle;

/// Bestow {5}{W}{W} (CR 702.103): as an Aura, the enchanted creature gets +4/+4 (CR 613.4c) and has flying and first strike (CR 613.1f).
pub static BESTOWED: CardDef = bestow::bestowed(oracle::CELESTIAL_ARCHON);

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<4, 4>, "Enchanted creature gets +4/+4."),
        static_ability(Layer::Ability, attach::attached_object, statics::have_flying_and_first_strike, "Enchanted creature has flying and first strike."),
    ],
    bestow: Some(&BESTOWED),
    bestow_cost: mana("{5}{W}{W}"),
    ..oracle::CELESTIAL_ARCHON
};

pub static EXTRA: &[&CardDef] = &[&BESTOWED];
