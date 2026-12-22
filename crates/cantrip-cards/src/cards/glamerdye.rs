use cantrip_api::*;
use cantrip_mechanics::{targets, text_change};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL_OR_PERMANENT], text_change::replace_a_color_word_of_target),
    // "Retrace (You may cast this card from your graveyard by discarding a land card in addition to paying its other costs.)"
    // (CR 702.81a)
    keywords: Keywords::of(&[Keyword::Retrace]),
    ..oracle::GLAMERDYE
};
