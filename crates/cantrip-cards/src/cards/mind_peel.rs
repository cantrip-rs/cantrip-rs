use cantrip_api::*;
use cantrip_mechanics::replacements::BUYBACK;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target player discards a card." (CR 701.9a): the chosen player discards one card of their choice.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effects::target_player_discards::<1>),
    // "Buyback {2}{B}{B} (You may pay an additional {2}{B}{B} as you cast this spell. If you do, put this card into your hand as
    // it resolves.)" (CR 702.27a): the buyback cost is paid, so BUYBACK sends the card to its owner's hand.
    kicker: kicker(mana("{2}{B}{B}")),
    replacements: &[BUYBACK],
    ..oracle::MIND_PEEL
};
