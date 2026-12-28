use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Choose one" (CR 700.2).
static MODAL: ModalDef = modes(&[
    mode(|g, item| effects::draw(g, item, 3), "Do Homework — Draw three cards."),
    mode(effects::counter_first_target_then_draw, "Fight Crime — Counter target spell. Draw a card.").targets(&[targets::SPELL]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::SCHOOL_DAZE };
