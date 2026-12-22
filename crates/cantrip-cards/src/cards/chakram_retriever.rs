use cantrip_api::*;
use cantrip_mechanics::{effects, partner_with, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!("Chakram Slinger", "Partner with Chakram Slinger (When this creature enters, target player may put Chakram Slinger into their hand from their library, then shuffle.)"),
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::spell_you_cast_during_your_turn),
            effects::untap_targets,
            "Whenever you cast a spell during your turn, untap target creature.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::CHAKRAM_RETRIEVER
};
