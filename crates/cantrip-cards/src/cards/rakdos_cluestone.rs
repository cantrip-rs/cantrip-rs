use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::Black, Color::Red]), "{T}: Add {B} or {R}."),
        lands::sacrifice_to_draw(cost("{B}{R}, {T}"), "{B}{R}, {T}, Sacrifice this artifact: Draw a card."),
    ],
    ..oracle::RAKDOS_CLUESTONE
};
