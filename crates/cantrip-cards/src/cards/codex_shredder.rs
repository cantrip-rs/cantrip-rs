use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::target_player_mills::<1>, "{T}: Target player mills a card.").targets(&[targets::PLAYER]),
        ability(
            cost("{5}, {T}").and(SACRIFICE_THIS),
            effects::return_first_target_to_hand,
            "{5}, {T}, Sacrifice this artifact: Return target card from your graveyard to your hand.",
        )
        .targets(&[targets::CARD_IN_YOUR_GRAVEYARD]),
    ],
    ..oracle::CODEX_SHREDDER
};
