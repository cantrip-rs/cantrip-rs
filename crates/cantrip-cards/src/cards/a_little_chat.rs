use cantrip_api::*;
use cantrip_mechanics::{casualty, library};
use cantrip_oracle as oracle;

/// "Look at the top two cards of your library. Put one of them into your hand and the other on the bottom of your library."
/// Casualty 1 copies the spell, and the copy resolves first (CR 702.153a, 707.10).
fn look_at_top_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top_two_take_one_other_on_bottom(g, item.controller, item.object)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], look_at_top_two),
    optional_cost: Some(casualty::optional::<1>()),
    labels: &["Cast without casualty", "Casualty 1: sacrifice a creature with power 1 or greater"],
    abilities: &[casualty::trigger("Casualty 1 (As you cast this spell, you may sacrifice a creature with power 1 or greater. When you do, copy this spell.)")],
    ..oracle::A_LITTLE_CHAT
};
