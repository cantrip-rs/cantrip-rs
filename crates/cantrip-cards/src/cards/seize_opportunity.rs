use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets};
use cantrip_oracle as oracle;

static MODAL: ModalDef = modes(&[
    mode(library::exile_top_two_cards_play_until_end_of_next_turn, "Exile the top two cards of your library. Until the end of your next turn, you may play those cards."),
    mode(effects::targets_get::<2, 1>, "Up to two target creatures each get +2/+1 until end of turn.").targets(&[targets::CREATURE.between(0, 2)]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::SEIZE_OPPORTUNITY };
