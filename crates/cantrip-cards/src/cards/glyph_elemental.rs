use cantrip_api::*;
use cantrip_mechanics::{attach, bestow, effects, statics, triggers::LANDFALL};
use cantrip_oracle as oracle;

/// Bestow {1}{W} (CR 702.103): as an Aura, the enchanted creature gets +1/+1 for each +1/+1 counter on this Aura (CR 613.4c, 122.1).
/// Landfall puts a +1/+1 counter on this permanent (CR 603.6a, 122.1), whether it is a creature or a bestowed Aura; the static counts
/// the counters on the Aura itself, the source of the static, not on the creature it enchants.
pub static BESTOWED: CardDef = bestow::bestowed(oracle::GLYPH_ELEMENTAL);

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        LANDFALL,
        effects::plus_one_counter_on_this,
        "Landfall \u{2014} Whenever a land you control enters, put a +1/+1 counter on this permanent.",
    )],
    statics: &[static_ability(
        Layer::PtModify,
        attach::attached_object,
        statics::plus_one_for_each_plus_one_counter_on_this,
        "Enchanted creature gets +1/+1 for each +1/+1 counter on this Aura.",
    )],
    bestow: Some(&BESTOWED),
    bestow_cost: mana("{1}{W}"),
    ..oracle::GLYPH_ELEMENTAL
};

pub static EXTRA: &[&CardDef] = &[&BESTOWED];
