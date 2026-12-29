use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::Green, Color::White]), "{T}: Add {G} or {W}."),
        lands::sacrifice_to_draw(cost("{G}{W}, {T}"), "{G}{W}, {T}, Sacrifice this artifact: Draw a card."),
    ],
    ..oracle::SELESNYA_CLUESTONE
};
