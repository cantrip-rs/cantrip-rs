use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, |g, item| effects::draw(g, item, 1), "When this creature enters, draw a card."),
        triggered(
            triggers::CREATURE_SPELL_YOU_CAST,
            |g, item| effects::may_pay_to_return_this_to_hand(g, item, cost("{G}{G}")),
            "Whenever you cast a creature spell, you may pay {G}{G}. If you do, return this card from your graveyard to your hand.",
        )
        // It returns this card from the graveyard, so it functions only there (CR 113.6m).
        .functions_in(IN_A_GRAVEYARD),
    ],
    ..oracle::MASKED_ADMIRERS
};
