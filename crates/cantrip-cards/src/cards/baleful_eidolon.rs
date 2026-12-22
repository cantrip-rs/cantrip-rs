use cantrip_api::*;
use cantrip_mechanics::{attach, bestow, statics};
use cantrip_oracle as oracle;

/// Bestow {4}{B} (CR 702.103): as an Aura, the enchanted creature gets +1/+1 (CR 613.4c) and has deathtouch (CR 613.1f).
pub static BESTOWED: CardDef = bestow::bestowed(oracle::BALEFUL_EIDOLON);

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<1, 1>, "Enchanted creature gets +1/+1."),
        static_ability(Layer::Ability, attach::attached_object, statics::have_deathtouch, "Enchanted creature has deathtouch."),
    ],
    bestow: Some(&BESTOWED),
    bestow_cost: mana("{4}{B}"),
    ..oracle::BALEFUL_EIDOLON
};

pub static EXTRA: &[&CardDef] = &[&BESTOWED];
