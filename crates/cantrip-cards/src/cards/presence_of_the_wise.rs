use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "You gain 2 life for each card in your hand." (CR 119.3, 608.2c): counted as the spell resolves, when the spell is no longer
/// in the hand.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::gain_life_per_card_in_your_hand::<2>),
    ..oracle::PRESENCE_OF_THE_WISE
};
