use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::gain_one_life, "{T}: You gain 1 life."),
        ability(TAP.and(discard_cards(1)), effects::gain_life_amount::<3>, "{T}, Discard a card: You gain 3 life."),
    ],
    ..oracle::SKULLMEAD_CAULDRON
};
