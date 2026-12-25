use cantrip_api::*;
use cantrip_mechanics::{effects, forecast};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], |g, item| {
        effects::each_player_draws_that_many(g, item.x);
        Ok(())
    }),
    abilities: &[forecast::ability(
        "Forecast \u{2014} {2}{U}, Reveal this card from your hand: Each player draws a card. (Activate only during your upkeep and only once each turn.)",
        cost("{2}{U}"),
        &[],
        effects::each_player_draws_a_card,
    )],
    ..oracle::SKYSCRIBING
};
