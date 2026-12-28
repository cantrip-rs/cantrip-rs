use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}{U}{B}"),
            delayed::this_turn_0,
            "{1}{U}{B}: Whenever a card is put into an opponent's graveyard from anywhere this turn, that player loses 1 life.",
        ),
        ability(cost("{2}{U}{B}"), effects::target_player_mills::<2>, "{2}{U}{B}: Target player mills two cards.").targets(&[targets::PLAYER]),
    ],
    delayed: &[triggered(
        triggers::CARD_PUT_INTO_AN_OPPONENTS_GRAVEYARD,
        effects::that_player_loses_life::<1>,
        "Whenever a card is put into an opponent's graveyard from anywhere this turn, that player loses 1 life.",
    )],
    ..oracle::DUSKMANTLE_GUILDMAGE
};
