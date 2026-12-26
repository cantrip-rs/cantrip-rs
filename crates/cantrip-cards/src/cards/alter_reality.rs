use cantrip_api::*;
use cantrip_mechanics::{flashback, targets, text_change};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL_OR_PERMANENT], text_change::replace_a_color_word_of_target),
    ways: &[flashback::way(cost("{1}{U}"), "Flashback {1}{U} (You may cast this card from your graveyard for its flashback cost. Then exile it.)")],
    ..oracle::ALTER_REALITY
};
