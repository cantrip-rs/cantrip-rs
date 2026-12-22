use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::replacements::BUYBACK;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target creature gets +3/+0 until end of turn." (CR 611.2a): the continuous effect lasts to the end of the turn, and an
/// illegal target is not affected (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gets::<3, 0>),
    // "Buyback {3} ..." (CR 702.27a): BUYBACK sends the card to its owner's hand when the buyback cost is paid.
    kicker: kicker(mana("{3}")),
    replacements: &[BUYBACK],
    ..oracle::SEETHING_ANGER
};
