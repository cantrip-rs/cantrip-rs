use cantrip_api::*;
use cantrip_mechanics::{attach, bestow, mentor, statics};
use cantrip_oracle as oracle;

/// Bestow {3}{W} (CR 702.103): as an Aura, the enchanted creature gets +2/+2 (CR 613.4c) and has mentor (CR 613.1f, 702.134a), an
/// ability of that creature: its power is what mentor compares, and it is what attacks. The card's own mentor is the card's.
pub static BESTOWED: CardDef = bestow::bestowed(oracle::NYXBORN_UNICORN);

pub static CARD: CardDef = CardDef {
    abilities: &[mentor::MENTOR],
    delayed: &[mentor::MENTOR],
    statics: &[
        static_ability(
            Layer::PtModify,
            attach::attached_object,
            statics::plus_pt::<2, 2>,
            "Enchanted creature gets +2/+2.",
        ),
        static_ability(
            Layer::Ability,
            attach::attached_object,
            statics::grant_delayed_ability,
            "Enchanted creature has mentor.",
        ),
    ],
    bestow: Some(&BESTOWED),
    bestow_cost: mana("{3}{W}"),
    ..oracle::NYXBORN_UNICORN
};

pub static EXTRA: &[&CardDef] = &[&BESTOWED];
