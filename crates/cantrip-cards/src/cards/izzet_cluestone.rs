use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::Blue, Color::Red]), "{T}: Add {U} or {R}."),
        ability(cost("{U}{R}").and(TAP).and(SACRIFICE_THIS), effects::draw_a_card, "{U}{R}, {T}, Sacrifice this artifact: Draw a card."),
    ],
    ..oracle::IZZET_CLUESTONE
};
