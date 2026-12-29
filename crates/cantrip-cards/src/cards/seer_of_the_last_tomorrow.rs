use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{U}, {T}, Discard a card: Target player mills three cards." (CR 602.2, 602.5, 701.17a, 115.1): the cost includes {T}, so summoning
/// sickness stops it on the turn it enters (CR 302.6), and the discard is a cost paid as it is activated.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{U}").and(TAP).and(discard_cards(1)), effects::target_player_mills::<3>,
        "{U}, {T}, Discard a card: Target player mills three cards.").targets(&[targets::PLAYER])],
    ..oracle::SEER_OF_THE_LAST_TOMORROW
};
