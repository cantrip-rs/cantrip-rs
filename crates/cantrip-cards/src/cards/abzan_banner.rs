use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::White, Color::Black, Color::Green]), "{T}: Add {W}, {B}, or {G}."),
        lands::sacrifice_to_draw(cost("{W}{B}{G}, {T}"), "{W}{B}{G}, {T}, Sacrifice this artifact: Draw a card."),
    ],
    ..oracle::ABZAN_BANNER
};
