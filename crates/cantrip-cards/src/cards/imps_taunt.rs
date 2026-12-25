use cantrip_api::*;
use cantrip_mechanics::replacements::BUYBACK;
use cantrip_mechanics::{combat, targets};
use cantrip_oracle as oracle;

/// "Buyback {3} (You may pay an additional {3} as you cast this spell. If you do, put this card into your hand as it
/// resolves.)" (CR 702.27a): the buyback cost is paid, so BUYBACK sends the card to its owner's hand instead of the graveyard.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], combat::target_creature_attacks_this_turn_if_able),
    lasting_rules: &[LastingRule { text: "Target creature attacks this turn if able.", ..combat::MUST_ATTACK_THIS_TURN }],
    kicker: kicker(mana("{3}")),
    replacements: &[BUYBACK],
    ..oracle::IMPS_TAUNT
};
