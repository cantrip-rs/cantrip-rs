use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::Black, Color::Green]), "{T}: Add {B} or {G}."),
        lands::sacrifice_to_draw(cost("{B}{G}, {T}"), "{B}{G}, {T}, Sacrifice this artifact: Draw a card."),
    ],
    ..oracle::GOLGARI_CLUESTONE
};
