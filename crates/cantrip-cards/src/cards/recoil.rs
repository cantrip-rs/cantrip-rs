use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return target permanent to its owner's hand. Then that player discards a card" (CR 701.9a, 608.2c): the owner of the permanent
/// chooses and discards a card once it is in their hand.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PERMANENT], effects::return_first_target_to_hand_then_its_owner_discards_a_card),
    ..oracle::RECOIL
};
