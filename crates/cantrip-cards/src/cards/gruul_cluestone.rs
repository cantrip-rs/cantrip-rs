use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::Red, Color::Green]), "{T}: Add {R} or {G}."),
        ability(cost("{R}{G}").and(TAP).and(SACRIFICE_THIS), effects::draw_a_card, "{R}{G}, {T}, Sacrifice this artifact: Draw a card."),
    ],
    ..oracle::GRUUL_CLUESTONE
};
