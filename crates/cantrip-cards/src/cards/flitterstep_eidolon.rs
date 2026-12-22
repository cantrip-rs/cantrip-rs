use cantrip_api::*;
use cantrip_mechanics::{attach, bestow, statics};
use cantrip_oracle as oracle;

/// Bestow {5}{U} (CR 702.103): as an Aura, the enchanted creature gets +1/+1 (CR 613.4c) and can't be blocked. That is
/// a rule of the Aura about the creature (CR 509.1b), not an ability the creature has, so a creature that loses all abilities still
/// can't be blocked. The card's own "This creature can't be blocked" is its core keyword.
pub static BESTOWED: CardDef = bestow::bestowed(oracle::FLITTERSTEP_EIDOLON);

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<1, 1>, "Enchanted creature gets +1/+1."),
    ],
    block_rules: &[attach::equipped_creature_cant_be_blocked],
    bestow: Some(&BESTOWED),
    bestow_cost: mana("{5}{U}"),
    ..oracle::FLITTERSTEP_EIDOLON
};

pub static EXTRA: &[&CardDef] = &[&BESTOWED];
