use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Choose one — Counter target spell unless its controller pays {4}. / Draw two cards." (CR 700.2, 608.2b)
static MODAL: ModalDef = modes(&[
    mode(effects::counter_first_target_unless_pays::<4>, "Counter target spell unless its controller pays {4}.").targets(&[targets::SPELL]),
    mode(|g, item| effects::draw(g, item, 2), "Draw two cards."),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::SOUL_READ };
