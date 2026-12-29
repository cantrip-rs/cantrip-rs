use cantrip_api::*;
use cantrip_mechanics::{effects, hand, targets};
use cantrip_oracle as oracle;

/// "Discard up to two cards, then draw that many cards." (CR 701.9a, 121.1): chosen as the spell resolves, none included; as many
/// are drawn as were discarded.
fn discard_up_to_two_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    hand::discard_up_to_then_draw(g, item.controller, item.object, 2)
}

/// "Choose one" (CR 700.2).
static MODAL: ModalDef = modes(&[
    mode(effects::damage_first_target::<3>, "Cathartic Pyre deals 3 damage to target creature or planeswalker.")
        .targets(&[targets::CREATURE_OR_PLANESWALKER]),
    mode(discard_up_to_two_then_draw, "Discard up to two cards, then draw that many cards."),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::CATHARTIC_PYRE };
