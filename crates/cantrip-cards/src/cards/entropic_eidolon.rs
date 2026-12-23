use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "{B}, Sacrifice this creature: Target player loses 1 life and you gain 1 life." (CR 119.3)
        ability(
            cost("{B}").and(SACRIFICE_THIS),
            effects::target_player_loses_n_life_you_gain_n::<1>,
            "{B}, Sacrifice this creature: Target player loses 1 life and you gain 1 life.",
        )
        .targets(&[targets::PLAYER]),
        // "Whenever you cast a multicolored spell, you may return this card from your graveyard to your hand." (CR 113.6k)
        triggered(
            triggers::MULTICOLORED_SPELL_YOU_CAST,
            effects::may_return_this_card_to_hand,
            "Whenever you cast a multicolored spell, you may return this card from your graveyard to your hand.",
        )
        .functions_in(IN_A_GRAVEYARD),
    ],
    ..oracle::ENTROPIC_EIDOLON
};
