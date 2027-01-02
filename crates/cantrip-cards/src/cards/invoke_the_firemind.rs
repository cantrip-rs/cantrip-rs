use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Draw X cards." (CR 121.1, 107.3)
fn draw_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, item.x)
}

/// Choose one (CR 700.2): draw X cards, or Invoke the Firemind deals X damage to any target (CR 120.3, 115.1).
static MODAL: ModalDef = modes(&[
    mode(draw_x, "Draw X cards."),
    mode(effects::damage_first_target_x, "Invoke the Firemind deals X damage to any target.").targets(&[targets::ANY]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::INVOKE_THE_FIREMIND };
