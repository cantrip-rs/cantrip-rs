use cantrip_api::*;
use cantrip_mechanics::{afflict, effects};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        afflict::trigger::<2>("Afflict 2 (Whenever this creature becomes blocked, defending player loses 2 life.)"),
        ability(
            cost("{2}{B}").and(discard_cards(1)),
            effects::this_gets::<2, 2>,
            "{2}{B}, Discard a card: This creature gets +2/+2 until end of turn.",
        ),
    ],
    ..oracle::MERCILESS_ETERNAL
};
