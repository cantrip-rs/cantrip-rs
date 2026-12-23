use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "When this creature enters, surveil 2." (CR 701.25a)
        triggered(triggers::THIS_ENTERS, |g, item| effects::surveil(g, item, 2), "When this creature enters, surveil 2."),
        // "Whenever an opponent draws their second card each turn, you may return this card from your graveyard to your hand." (CR 113.6k)
        triggered(
            triggers::AN_OPPONENT_DRAWS_THEIR_SECOND_CARD,
            effects::may_return_this_card_to_hand,
            "Whenever an opponent draws their second card each turn, you may return this card from your graveyard to your hand.",
        )
        .functions_in(IN_A_GRAVEYARD),
    ],
    ..oracle::DOGGED_DETECTIVE
};
