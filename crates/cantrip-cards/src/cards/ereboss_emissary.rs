use cantrip_api::*;
use cantrip_mechanics::{attach, bestow, statics, targets::filters};
use cantrip_oracle as oracle;

/// Bestow {5}{B} (CR 702.103): as an Aura, the enchanted creature gets +3/+3 (CR 613.4c). "Discard a creature card:" is an activation
/// cost (CR 602.1a), and the ability gives this creature +2/+2 until end of turn (CR 611.2a), or, while this permanent is an Aura, the
/// enchanted creature (`bestow::pump_this_or_enchanted`, which judges the Aura when the ability resolves).
pub static BESTOWED: CardDef = bestow::bestowed(oracle::EREBOSS_EMISSARY);

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        discard(1, filters::creature),
        bestow::pump_this_or_enchanted::<2, 2>,
        "Discard a creature card: This creature gets +2/+2 until end of turn. If this permanent is an Aura, enchanted creature gets +2/+2 until end of turn instead.",
    )],
    statics: &[static_ability(
        Layer::PtModify,
        attach::attached_object,
        statics::plus_pt::<3, 3>,
        "Enchanted creature gets +3/+3.",
    )],
    bestow: Some(&BESTOWED),
    bestow_cost: mana("{5}{B}"),
    ..oracle::EREBOSS_EMISSARY
};

pub static EXTRA: &[&CardDef] = &[&BESTOWED];
