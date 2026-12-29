use cantrip_api::*;
use cantrip_mechanics::replacements::{clues_instead, tokens_under_your_control};
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

const CLUES_INSTEAD: Question = Question::new(
    "Flitwing", "create that many Clue tokens instead?", "If you don't, the tokens are created as usual", "Clues", "Don't",
);

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::TokenCreation,
        tokens_under_your_control,
        clues_instead,
        "creates that many Clue tokens instead",
    )
    .optional(&CLUES_INSTEAD)],
    ..oracle::FLITWING_LYEV_DETECTIVE
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
