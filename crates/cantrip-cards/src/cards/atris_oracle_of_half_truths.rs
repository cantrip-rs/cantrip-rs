use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::target_opponent_separates_top_n_you_keep_a_pile::<3>,
        "When Atris enters, target opponent looks at the top three cards of your library and separates them into a face-down pile and a face-up pile. Put one pile into your hand and the other into your graveyard.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::ATRIS_ORACLE_OF_HALF_TRUTHS
};
