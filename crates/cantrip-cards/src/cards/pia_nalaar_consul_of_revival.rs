use cantrip_api::*;
use cantrip_mechanics::{lands, statics, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::your_of_subtype::<{ lands::sub(Subtype::Thopter) }>,
        statics::have_haste,
        "Thopters you control have haste.",
    )],
    abilities: &[triggered(
        triggers::YOU_PLAY_A_LAND_OR_CAST_A_SPELL_FROM_EXILE,
        tokens::create_a_thopter,
        "Whenever you play a land from exile or cast a spell from exile, create a 1/1 colorless Thopter artifact creature token with flying.",
    )],
    ..oracle::PIA_NALAAR_CONSUL_OF_REVIVAL
};

pub static EXTRA: &[&CardDef] = &[&tokens::THOPTER];
