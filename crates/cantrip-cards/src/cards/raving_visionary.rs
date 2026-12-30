use cantrip_api::*;
use cantrip_mechanics::{effects, you_have_delirium};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{U}").and(TAP), effects::loot, "{U}, {T}: Draw a card, then discard a card."),
        ability(
            cost("{2}{U}").and(TAP),
            effects::draw_a_card,
            "Delirium \u{2014} {2}{U}, {T}: Draw a card. Activate only if there are four or more card types among cards in your graveyard.",
        )
        .condition(you_have_delirium),
    ],
    ..oracle::RAVING_VISIONARY
};
