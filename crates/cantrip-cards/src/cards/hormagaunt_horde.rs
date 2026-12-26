use cantrip_api::*;
use cantrip_mechanics::{effects, ravenous, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(ravenous::enters),
    abilities: &[
        ravenous::draw_trigger("When Hormagaunt Horde enters, if X is 5 or more, draw a card."),
        triggered(
            triggers::LANDFALL,
            |g, item| effects::may_pay_to_return_this_to_hand(g, item, cost("{2}{G}")),
            "Endless Swarm \u{2014} Whenever a land you control enters, you may pay {2}{G}. If you do, return this card from your graveyard to your hand.",
        )
        // It returns this card from the graveyard, so it functions only there (CR 113.6m).
        .functions_in(IN_A_GRAVEYARD),
    ],
    ..oracle::HORMAGAUNT_HORDE
};
