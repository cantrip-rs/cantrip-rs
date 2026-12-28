use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets};
use cantrip_oracle as oracle;

/// Choose two; the modes chosen are performed in the order printed (CR 700.2, 608.2c).
static MODAL: ModalDef = modes(&[
    mode(effects::target_player_gains::<7>, "Target player gains 7 life.").targets(&[targets::PLAYER]),
    mode(effects::put_first_target_on_top_of_library, "Put target noncreature permanent on top of its owner's library.")
        .targets(&[targets::NONCREATURE_PERMANENT]),
    mode(library::target_player_shuffles_graveyard_into_library, "Target player shuffles their graveyard into their library.").targets(&[targets::PLAYER]),
    mode(library::search_for_a_creature_card_to_hand, "Search your library for a creature card, reveal it, put it into your hand, then shuffle."),
])
.choose(2, 2);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::PRIMAL_COMMAND };
