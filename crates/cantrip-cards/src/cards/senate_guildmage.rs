use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{W}").and(TAP), effects::gain_life_amount::<2>, "{W}, {T}: You gain 2 life."),
        ability(cost("{U}").and(TAP), effects::loot, "{U}, {T}: Draw a card, then discard a card."),
    ],
    ..oracle::SENATE_GUILDMAGE
};
