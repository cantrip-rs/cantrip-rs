use cantrip_api::*;
use cantrip_mechanics::{effects, library};
use cantrip_oracle as oracle;

static MODAL: ModalDef = modes(&[
    mode(library::exile_top_two_cards_play_until_end_of_next_turn, "Come in Peace — Exile the top two cards of your library. Until the end of your next turn, you may play those cards."),
    mode(effects::damage_each_creature_and_player::<2>, "Shoot to Kill — Encounter the Unknown deals 2 damage to each creature and each player."),
])
.choose(1, 1);

pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    ..oracle::ENCOUNTER_THE_UNKNOWN
};
