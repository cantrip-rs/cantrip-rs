use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}").and(TAP),
            effects::loot,
            "{1}, {T}: Draw a card, then discard a card.",
        ),
    ],
    ..oracle::DRAGONBORN_LOOTER
};
