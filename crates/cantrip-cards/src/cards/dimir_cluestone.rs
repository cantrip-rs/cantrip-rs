use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::Blue, Color::Black]), "{T}: Add {U} or {B}."),
        ability(cost("{U}{B}").and(TAP).and(SACRIFICE_THIS), effects::draw_a_card, "{U}{B}, {T}, Sacrifice this artifact: Draw a card."),
    ],
    ..oracle::DIMIR_CLUESTONE
};
