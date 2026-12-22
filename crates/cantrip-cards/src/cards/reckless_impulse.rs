use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { spell: spell(&[], library::exile_top_two_cards_play_until_end_of_next_turn), ..oracle::RECKLESS_IMPULSE };
