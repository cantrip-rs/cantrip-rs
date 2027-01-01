use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Choose one —" (CR 700.2a). "Foil Their Scheme — Counter target spell." "Learn Their Secrets — Draw two cards, then discard
/// two cards." (CR 701.6a, 701.9a): the draws come first.
static MODAL: ModalDef = modes(&[
    mode(effects::counter_first_target, "Foil Their Scheme \u{2014} Counter target spell.").targets(&[targets::SPELL]),
    mode(effects::draw_then_discard::<2, 2>, "Learn Their Secrets \u{2014} Draw two cards, then discard two cards."),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::YOU_FIND_THE_VILLAINS_LAIR };
