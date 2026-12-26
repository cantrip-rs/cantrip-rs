use cantrip_api::*;
use cantrip_mechanics::{flashback, library, select, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], |g, item| {
        library::put_from_target_players_library_into_graveyard(g, item, flashback::cards_with_flashback(select::up_to(3)))
    }),
    ..oracle::QUIET_SPECULATION
};
