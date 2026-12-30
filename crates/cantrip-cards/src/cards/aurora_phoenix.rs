use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::CASCADE,
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_with_cascade),
            effects::return_this_to_hand,
            "Whenever you cast a spell with cascade, return this card from your graveyard to your hand.",
        )
        // It returns this card from the graveyard, so it functions only there (CR 113.6m).
        .functions_in(IN_A_GRAVEYARD),
    ],
    ..oracle::AURORA_PHOENIX
};
