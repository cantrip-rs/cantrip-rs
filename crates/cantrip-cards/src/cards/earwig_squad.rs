use cantrip_api::*;
use cantrip_mechanics::{library, prowl, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[prowl::way(mana("{2}{B}"), "Prowl {2}{B}")],
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            library::exile_three_cards_from_target_players_library,
            "When this creature enters, if its prowl cost was paid, search target opponent's library for three cards and exile them. Then that player shuffles.",
        )
        .targets(&[targets::OPPONENT])
        .condition(prowl::its_cost_was_paid),
    ],
    ..oracle::EARWIG_SQUAD
};
