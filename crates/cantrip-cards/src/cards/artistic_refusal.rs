use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Choose one or both —" (CR 700.2): each chosen mode does its part in printed order (CR 608.2c); the counter mode has its own target
/// (CR 700.2c), and the draw mode needs none.
static MODAL: ModalDef = modes(&[
    mode(effects::counter_first_target, "Counter target spell.").targets(&[targets::SPELL]),
    mode(effects::draw_then_discard::<2, 1>, "Draw two cards, then discard a card."),
])
.choose(1, 2);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::ARTISTIC_REFUSAL };
