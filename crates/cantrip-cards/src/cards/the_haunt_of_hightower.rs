use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Flying, lifelink. Whenever The Haunt of Hightower attacks, defending player discards a card. Whenever a card is put into an
/// opponent's graveyard from anywhere, put a +1/+1 counter on The Haunt of Hightower." (CR 508.5, 603.2c): a token is no card.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            effects::defending_player_discards_a_card,
            "Whenever The Haunt of Hightower attacks, defending player discards a card.",
        ),
        triggered(
            triggers::CARD_PUT_INTO_AN_OPPONENTS_GRAVEYARD,
            effects::plus_one_counter_on_this,
            "Whenever a card is put into an opponent's graveyard from anywhere, put a +1/+1 counter on The Haunt of Hightower.",
        ),
    ],
    ..oracle::THE_HAUNT_OF_HIGHTOWER
};
