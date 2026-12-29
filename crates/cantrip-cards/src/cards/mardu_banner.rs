use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::Red, Color::White, Color::Black]), "{T}: Add {R}, {W}, or {B}."),
        lands::sacrifice_to_draw(cost("{R}{W}{B}, {T}"), "{R}{W}{B}, {T}, Sacrifice this artifact: Draw a card."),
    ],
    ..oracle::MARDU_BANNER
};
