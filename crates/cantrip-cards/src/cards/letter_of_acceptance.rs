use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

/// "{T}: Add one mana of any color." "{2}, {T}, Sacrifice this artifact: Draw a card."
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        lands::sacrifice_to_draw(cost("{2}, {T}"), "{2}, {T}, Sacrifice this artifact: Draw a card."),
    ],
    ..oracle::LETTER_OF_ACCEPTANCE
};
