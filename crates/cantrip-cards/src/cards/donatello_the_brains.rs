use cantrip_api::*;
use cantrip_mechanics::replacements::{plus_one, tokens_under_your_control};
use cantrip_mechanics::tokens::MUTAGEN;
use cantrip_oracle as oracle;

/// "If one or more tokens would be created under your control, those tokens plus a Mutagen token are created instead" (CR 614.1a):
/// whose they would be, not who makes them. "Partner—Character select" (CR 702.124) only lets a deck have two commanders: it does
/// nothing in play.
pub static CARD: CardDef = CardDef {
    replacements: &[plus_tokens(
        tokens_under_your_control,
        |q, me, _| vec![plus_one(q, me, &MUTAGEN)],
        "creates those tokens plus a Mutagen token instead",
    )],
    ..oracle::DONATELLO_THE_BRAINS
};

pub static EXTRA: &[&CardDef] = &[&MUTAGEN];
