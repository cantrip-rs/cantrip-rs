use cantrip_api::*;
use cantrip_mechanics::replacements::BUYBACK;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return target creature card from your graveyard to your hand." (CR 400.7): the card goes to its owner's hand, if it is
/// still in the graveyard and still a legal target (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD], effects::return_first_target_to_hand),
    // "Buyback {3} ..." (CR 702.27a): BUYBACK sends the card to its owner's hand when the buyback cost is paid.
    kicker: kicker(mana("{3}")),
    replacements: &[BUYBACK],
    ..oracle::DISTURBED_BURIAL
};
