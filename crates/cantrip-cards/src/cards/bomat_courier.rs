use cantrip_api::*;
use cantrip_mechanics::{effects, library, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            library::exile_top_card_face_down_unseen,
            "Whenever this creature attacks, exile the top card of your library face down. (You can't look at it.)",
        ),
        ability(
            cost("{R}").and(DISCARD_HAND).and(SACRIFICE_THIS),
            effects::return_exiled_to_hand,
            "{R}, Discard your hand, Sacrifice this creature: Put all cards exiled with this creature into their owners' hands.",
        ),
    ],
    ..oracle::BOMAT_COURIER
};
