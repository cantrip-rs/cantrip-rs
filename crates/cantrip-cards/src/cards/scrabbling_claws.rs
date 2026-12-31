use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::target_player_exiles_a_card_from_their_graveyard, "{T}: Target player exiles a card from their graveyard.")
            .targets(&[targets::PLAYER]),
        ability(
            cost("{1}").and(SACRIFICE_THIS),
            effects::exile_first_target_then_draw_a_card,
            "{1}, Sacrifice this artifact: Exile target card from a graveyard. Draw a card.",
        )
        .targets(&[targets::CARD_IN_A_GRAVEYARD]),
    ],
    ..oracle::SCRABBLING_CLAWS
};
