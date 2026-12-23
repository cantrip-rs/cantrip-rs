use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "{U}, Sacrifice this creature: Target player mills three cards." (CR 701.17)
        ability(cost("{U}").and(SACRIFICE_THIS), effects::target_player_mills::<3>, "{U}, Sacrifice this creature: Target player mills three cards.")
            .targets(&[targets::PLAYER]),
        // "Whenever you cast a multicolored spell, you may return this card from your graveyard to your hand." (CR 113.6k)
        triggered(
            triggers::MULTICOLORED_SPELL_YOU_CAST,
            effects::may_return_this_card_to_hand,
            "Whenever you cast a multicolored spell, you may return this card from your graveyard to your hand.",
        )
        .functions_in(IN_A_GRAVEYARD),
    ],
    ..oracle::ENIGMA_EIDOLON
};
