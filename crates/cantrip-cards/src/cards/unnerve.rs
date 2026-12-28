use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Each opponent discards two cards" (CR 701.9, 101.4): each opponent chooses two of their cards, and they are discarded together.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::each_opponent_discards_cards::<2>),
    ..oracle::UNNERVE
};
