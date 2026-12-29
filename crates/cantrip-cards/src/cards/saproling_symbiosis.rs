use cantrip_api::*;
use cantrip_mechanics::{creatures_you_control, flash_cost, tokens};
use cantrip_oracle as oracle;

/// "Create a 1/1 green Saproling creature token for each creature you control." (CR 111.1, 608.2h): the creatures are counted
/// once, as this resolves and before any token is made; the tokens are made at once.
fn create_a_saproling_for_each_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = creatures_you_control(g, item.controller) as u32;
    tokens::create(g, item.controller, &tokens::SAPROLING, count)?;
    Ok(())
}

/// "You may cast this spell as though it had flash if you pay {2} more to cast it." (`flash_cost`).
pub static CARD: CardDef = CardDef {
    optional_cost: Some(flash_cost::OPTIONAL_COST),
    labels: flash_cost::LABELS,
    spell: spell(&[], create_a_saproling_for_each_creature),
    ..oracle::SAPROLING_SYMBIOSIS
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
