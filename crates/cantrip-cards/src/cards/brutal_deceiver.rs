use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}"), library::look_at_your_top_card, "{1}: Look at the top card of your library."),
        ability(
            cost("{2}"),
            |g, item| library::reveal_top_card_pump_and_gain_if_land(g, item, 1, 0, Keyword::FirstStrike),
            "{2}: Reveal the top card of your library. If it's a land card, this creature gets +1/+0 and gains first strike until end of turn. Activate only once each turn.",
        )
        .once_each_turn(),
    ],
    ..oracle::BRUTAL_DECEIVER
};
