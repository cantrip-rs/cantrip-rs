use cantrip_api::*;
use cantrip_mechanics::{attach, bestow, statics};
use cantrip_oracle as oracle;

/// Bestow {3}{B} (CR 702.103): as an Aura, the enchanted creature gets +2/+1 (CR 613.4c) and can't block. "Enchanted creature can't
/// block" is a rule of the Aura (CR 509.1b), not an ability the creature gains, so it is `attach::enchanted_creature_cant_block`.
pub static BESTOWED: CardDef = bestow::bestowed(oracle::GNARLED_SCARHIDE);

pub static CARD: CardDef = CardDef {
    // "This creature can't block." (CR 509.1b): as a creature, this card cannot be declared as a blocker.
    keywords: Keywords::of(&[Keyword::CantBlock]),
    statics: &[static_ability(
        Layer::PtModify,
        attach::attached_object,
        statics::plus_pt::<2, 1>,
        "Enchanted creature gets +2/+1.",
    )],
    block_rules: &[attach::enchanted_creature_cant_block],
    bestow: Some(&BESTOWED),
    bestow_cost: mana("{3}{B}"),
    ..oracle::GNARLED_SCARHIDE
};

pub static EXTRA: &[&CardDef] = &[&BESTOWED];
