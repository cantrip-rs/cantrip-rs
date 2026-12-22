use cantrip_api::*;
use cantrip_mechanics::{attach, bestow, statics};
use cantrip_oracle as oracle;

/// Bestow {5}{R} (CR 702.103): as an Aura, the enchanted creature gets +2/+2 (CR 613.4c) and has first strike (CR 613.1f).
pub static BESTOWED: CardDef = bestow::bestowed(oracle::SPEARPOINT_OREAD);

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<2, 2>, "Enchanted creature gets +2/+2."),
        static_ability(Layer::Ability, attach::attached_object, statics::have_first_strike, "Enchanted creature has first strike."),
    ],
    bestow: Some(&BESTOWED),
    bestow_cost: mana("{5}{R}"),
    ..oracle::SPEARPOINT_OREAD
};

pub static EXTRA: &[&CardDef] = &[&BESTOWED];
