use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::replacements::BUYBACK;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target creature gets +2/+2 until end of turn." (CR 611.2a): the continuous effect is set by the helper's constants,
/// and an illegal target is not affected (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gets::<2, 2>),
    // "Buyback {4} ..." (CR 702.27a): BUYBACK sends the card to its owner's hand when the buyback cost is paid.
    kicker: kicker(mana("{4}")),
    replacements: &[BUYBACK],
    ..oracle::ELVISH_FURY
};
