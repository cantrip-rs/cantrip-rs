use cantrip_api::*;
use cantrip_mechanics::{attach, bestow, statics, targets::filters};
use cantrip_oracle as oracle;

/// Bestow {4}{W} (CR 702.103): as an Aura, the enchanted creature gets +3/+2 (CR 613.4c) and can't attack alone.
pub static BESTOWED: CardDef = bestow::bestowed(oracle::SIGHTLESS_BRAWLER);

pub static CARD: CardDef = CardDef {
    // "This creature can't attack alone" (CR 508.1c) and "Enchanted creature ... can't attack alone": each rule is about one creature,
    // and a declaration with it has at least one other attacker (the same rule as Pet Sehlat's, once for itself and once for the enchanted creature).
    combat_groups: &[
        CombatGroupRule { role: CombatRole::Attacker, about: Some(filters::this_permanent), at_least: 2, at_most: u32::MAX },
        CombatGroupRule { role: CombatRole::Attacker, about: Some(attach::attached_to_it), at_least: 2, at_most: u32::MAX },
    ],
    statics: &[static_ability(
        Layer::PtModify,
        attach::attached_object,
        statics::plus_pt::<3, 2>,
        "Enchanted creature gets +3/+2.",
    )],
    bestow: Some(&BESTOWED),
    bestow_cost: mana("{4}{W}"),
    ..oracle::SIGHTLESS_BRAWLER
};

pub static EXTRA: &[&CardDef] = &[&BESTOWED];
