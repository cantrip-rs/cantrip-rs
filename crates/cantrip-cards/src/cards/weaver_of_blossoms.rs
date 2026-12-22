use cantrip_api::*;
use cantrip_oracle as oracle;

/// The nightbound face: "{T}: Add two mana of any one color." Daybound and nightbound are the core's, read from the card's JSON.
pub static BACK: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add_any_color(2), "{T}: Add two mana of any one color.")],
    ..oracle::BLOSSOM_CLAD_WEREWOLF
};

/// The daybound face: "{T}: Add one mana of any color." Daybound and nightbound are the core's, read from the card's JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color.")],
    back: Some(&BACK),
    ..oracle::WEAVER_OF_BLOSSOMS
};
