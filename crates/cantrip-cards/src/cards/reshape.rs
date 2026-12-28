use cantrip_api::*;
use cantrip_mechanics::{library, select, targets};
use cantrip_oracle as oracle;

/// "Search your library for an artifact card with mana value X or less, put it onto the battlefield, then shuffle."
/// (CR 107.3a, 701.23): an {X} in a library card's cost is 0 (CR 202.3e).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::artifact_cards(select::up_to(1)).with(select::mana_value_at_most(item.x));
    library::find_to_battlefield(g, item.controller, item.object, rule, false)?;
    Ok(())
}

/// "As an additional cost to cast this spell, sacrifice an artifact." (CR 601.2b, 118.8)
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    additional_cost: Some(Cost::sacrifice(1, targets::filters::artifact)),
    ..oracle::RESHAPE
};
