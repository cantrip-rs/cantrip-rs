use cantrip_api::*;
use cantrip_mechanics::{effects, level_up};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        level_up::ability(mana("{1}{U}"), "Level up {1}{U}"),
        ability(TAP, effects::draw_then_discard::<1, 1>, "{T}: Draw a card, then discard a card.")
            .condition(level_up::band_condition::<1, 2>),
        ability(TAP, |g, item| effects::draw(g, item, 1), "{T}: Draw a card.").condition(level_up::band_condition::<3, { i32::MAX }>),
    ],
    ..oracle::ENCLAVE_CRYPTOLOGIST
};
