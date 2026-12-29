use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Draw three cards." (CR 121.1)
fn draw_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 3)
}

/// Choose one (CR 700.2): draw three cards, or return up to two target creatures to their owners' hands (CR 115.1, 400.3).
static MODAL: ModalDef = modes(&[
    mode(draw_three, "Draw three cards."),
    mode(effects::return_each_target_to_hand, "Return up to two target creatures to their owners' hands.")
        .targets(&[targets::CREATURE.between(0, 2)]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::READ_THE_TIDES };
