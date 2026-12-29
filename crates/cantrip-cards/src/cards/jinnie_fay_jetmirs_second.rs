use cantrip_api::*;
use cantrip_mechanics::replacements::{become_tokens, tokens_you_would_create};
use cantrip_mechanics::tokens::CAT_GREEN;
use cantrip_oracle as oracle;

/// A 2/2 green Cat creature token with haste (CR 111.4).
pub static CAT_HASTE: CardDef = CardDef { keywords: Keywords::of(&[Keyword::Haste]), ..CAT_GREEN };

/// A 3/1 green Dog creature token with vigilance (CR 111.4).
pub static DOG_VIGILANCE: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Vigilance]),
    ..token!(Dog)
};

fn cats_instead(q: &dyn Query, me: &Asker, p: &mut Proposal) {
    if let Proposal::TokenCreation(t) = p {
        become_tokens(q, me, t, &CAT_HASTE);
    }
}

fn dogs_instead(q: &dyn Query, me: &Asker, p: &mut Proposal) {
    if let Proposal::TokenCreation(t) = p {
        become_tokens(q, me, t, &DOG_VIGILANCE);
    }
}

/// "You may instead create ...?" (CR 614.1a): asked of Jinnie Fay's controller; which of the two is asked after it.
static CATS_OR_DOGS: Question = Question::new(
    "JinnieFayCatsOrDogs",
    "create that many Cats with haste or that many Dogs with vigilance instead?",
    "You choose which next: 2/2 green Cats with haste, or 3/1 green Dogs with vigilance. If you don't, the tokens are created as they were.",
    "Create Cats or Dogs",
    "Don't",
);

pub static CARD: CardDef = CardDef {
    replacements: &[tokens_replaced_by_one_of(
        tokens_you_would_create,
        &[cats_instead, dogs_instead],
        "may create that many Cats with haste or Dogs with vigilance instead",
    )
    .optional(&CATS_OR_DOGS)],
    labels: &["that many 2/2 green Cat creature tokens with haste", "that many 3/1 green Dog creature tokens with vigilance"],
    ..oracle::JINNIE_FAY_JETMIRS_SECOND
};

pub static EXTRA: &[&CardDef] = &[&CAT_HASTE, &DOG_VIGILANCE];
