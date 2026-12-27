use cantrip_api::*;
use cantrip_mechanics::{flashback, library, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(
        &[targets::PLAYER, target(targets::card_in_their_graveyard).between(0, 3)],
        library::target_player_shuffles_chosen_graveyard_cards,
    ),
    ways: &[flashback::way(cost("{G}"), "Flashback {G}")],
    ..oracle::MEMORYS_JOURNEY
};
