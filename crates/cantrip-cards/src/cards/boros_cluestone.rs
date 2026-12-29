use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::Red, Color::White]), "{T}: Add {R} or {W}."),
        ability(cost("{R}{W}").and(TAP).and(SACRIFICE_THIS), effects::draw_a_card, "{R}{W}, {T}, Sacrifice this artifact: Draw a card."),
    ],
    ..oracle::BOROS_CLUESTONE
};
