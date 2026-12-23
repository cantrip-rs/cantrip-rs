use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, |g, item| effects::target_player_draws_then_discards(g, item, 0, 1, 1), "{T}: Target player draws a card, then discards a card.").targets(&[targets::PLAYER]),
    ],
    ..oracle::RECKLESS_SCHOLAR
};
