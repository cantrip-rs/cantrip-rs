use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, |g, item| effects::target_player_draws_then_discards(g, item, 0, 2, 2), "{T}: Target player draws two cards, then discards two cards.").targets(&[targets::PLAYER]),
    ],
    ..oracle::CEPHALID_BROKER
};
