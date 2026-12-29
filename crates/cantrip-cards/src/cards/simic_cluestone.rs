use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::Green, Color::Blue]), "{T}: Add {G} or {U}."),
        ability(cost("{G}{U}").and(TAP).and(SACRIFICE_THIS), effects::draw_a_card, "{G}{U}, {T}, Sacrifice this artifact: Draw a card."),
    ],
    ..oracle::SIMIC_CLUESTONE
};
