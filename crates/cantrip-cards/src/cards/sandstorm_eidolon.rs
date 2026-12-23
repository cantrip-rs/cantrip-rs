use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "{R}, Sacrifice this creature: Target creature can't block this turn." (CR 602.2, 509.1a)
        ability(cost("{R}").and(SACRIFICE_THIS), effects::first_target_cant_block_this_turn, "{R}, Sacrifice this creature: Target creature can't block this turn.")
            .targets(&[targets::CREATURE]),
        // "Whenever you cast a multicolored spell, you may return this card from your graveyard to your hand." (CR 113.6k)
        triggered(
            triggers::MULTICOLORED_SPELL_YOU_CAST,
            effects::may_return_this_card_to_hand,
            "Whenever you cast a multicolored spell, you may return this card from your graveyard to your hand.",
        )
        .functions_in(IN_A_GRAVEYARD),
    ],
    ..oracle::SANDSTORM_EIDOLON
};
