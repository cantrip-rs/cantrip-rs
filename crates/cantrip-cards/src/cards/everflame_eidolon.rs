use cantrip_api::*;
use cantrip_mechanics::{attach, bestow, statics};
use cantrip_oracle as oracle;

/// Bestow {2}{R} (CR 702.103): as an Aura, the enchanted creature gets +1/+1 (CR 613.4c). "{R}:" gives this creature +1/+0 until end of turn
/// (CR 611.2a), or, while this permanent is an Aura, the enchanted creature (`bestow::pump_this_or_enchanted`, judged when the ability resolves).
/// The ability is the card's own, and the bestowed permanent keeps it.
pub static BESTOWED: CardDef = bestow::bestowed(oracle::EVERFLAME_EIDOLON);

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{R}"),
        bestow::pump_this_or_enchanted::<1, 0>,
        "{R}: This creature gets +1/+0 until end of turn. If it's an Aura, enchanted creature gets +1/+0 until end of turn instead.",
    )],
    statics: &[static_ability(
        Layer::PtModify,
        attach::attached_object,
        statics::plus_pt::<1, 1>,
        "Enchanted creature gets +1/+1.",
    )],
    bestow: Some(&BESTOWED),
    bestow_cost: mana("{2}{R}"),
    ..oracle::EVERFLAME_EIDOLON
};

pub static EXTRA: &[&CardDef] = &[&BESTOWED];
