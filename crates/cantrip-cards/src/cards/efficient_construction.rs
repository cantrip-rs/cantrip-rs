use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::ARTIFACT_SPELL_YOU_CAST,
            tokens::create_a_thopter,
            "Whenever you cast an artifact spell, create a 1/1 colorless Thopter artifact creature token with flying.",
        ),
    ],
    ..oracle::EFFICIENT_CONSTRUCTION
};

pub static EXTRA: &[&CardDef] = &[&tokens::THOPTER];
