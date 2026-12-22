use cantrip_api::*;
use cantrip_mechanics::{targets, text_change};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL_OR_PERMANENT], text_change::replace_a_color_word_of_target), ..oracle::SLEIGHT_OF_MIND };
