use cantrip_api::*;
use cantrip_mechanics::{casualty, library, select};
use cantrip_oracle as oracle;

/// "Mill two cards, then you may return a creature card from your graveyard to your hand." (CR 701.17, 608.2c)
fn spell_effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::mill_then_return_a_card(g, item, 2, select::CREATURE_CARD)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], spell_effect),
    optional_cost: Some(casualty::optional::<1>()),
    labels: &["Cast without casualty", "Casualty 1: sacrifice a creature with power 1 or greater"],
    abilities: &[casualty::trigger("Casualty 1 (As you cast this spell, you may sacrifice a creature with power 1 or greater. When you do, copy this spell.)")],
    ..oracle::DIG_UP_THE_BODY
};
