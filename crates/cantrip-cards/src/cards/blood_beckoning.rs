use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return target creature card from your graveyard to your hand. If this spell was kicked, instead return two target creature
/// cards from your graveyard to your hand." One target, or exactly two different ones if the spell was kicked (CR 702.33g, 601.2c,
/// 115.3); those still legal as it resolves return together (CR 608.2b).
pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{3}")),
    spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD.if_paid(2, 2)], effects::return_each_target_to_hand),
    ..oracle::BLOOD_BECKONING
};
