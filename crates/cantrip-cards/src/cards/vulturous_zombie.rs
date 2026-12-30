use cantrip_api::*;
use cantrip_mechanics::{effects::plus_one_counter_on_this, triggers::CARD_PUT_INTO_AN_OPPONENTS_GRAVEYARD};
use cantrip_oracle as oracle;

/// "Flying" is from the printed keywords. "Whenever a card is put into an opponent's graveyard from anywhere, put a +1/+1 counter
/// on this creature." It triggers once for each card an opponent's graveyard receives (CR 603.2c), from any zone, and each card
/// puts its own counter on this creature (CR 122.1). A card in its controller's own graveyard does not trigger it.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(CARD_PUT_INTO_AN_OPPONENTS_GRAVEYARD, plus_one_counter_on_this,
        "Whenever a card is put into an opponent's graveyard from anywhere, put a +1/+1 counter on this creature.")],
    ..oracle::VULTUROUS_ZOMBIE
};
