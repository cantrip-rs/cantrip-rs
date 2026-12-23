use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, lands, permanents_with_subtype_you_control};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // Intervening "if" (CR 603.4): two or more Gates you control, the subtype read through this card's words (CR 612). This card is
    // not a Gate itself, so it is never counted.
    abilities: &[triggered(THIS_ENTERS, effects::may_draw_a_card, "When this creature enters, if you control two or more Gates, you may draw a card.")
        .condition(|q, asker| permanents_with_subtype_you_control(q, asker.controller, lands::word(q, asker.source, lands::sub(Subtype::Gate))) >= 2)],
    ..oracle::OPAL_LAKE_GATEKEEPERS
};
