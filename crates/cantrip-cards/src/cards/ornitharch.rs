use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::THIS_ENTERS, tribute};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, tokens::create_birds::<2>, "When this creature enters, if tribute wasn't paid, create two 1/1 white Bird creature tokens with flying.")
        .condition(tribute::was_not_paid)],
    enters: Some(tribute::enters::<2>),
    labels: tribute::LABELS,
    ..oracle::ORNITHARCH
};

pub static EXTRA: &[&CardDef] = &[&tokens::BIRD];
