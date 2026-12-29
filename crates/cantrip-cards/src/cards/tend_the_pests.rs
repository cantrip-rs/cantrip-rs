use cantrip_api::*;
use cantrip_mechanics::{history, targets, tokens};
use cantrip_oracle as oracle;

/// "Create X 1/1 black and green Pest creature tokens with "When this token dies, you gain 1 life," where X is the sacrificed
/// creature's power." (CR 608.2h): the power the creature last had on the battlefield; a negative one makes none
/// (CR 107.1b). A copy reads the creature the original spell's cost sacrificed (CR 707.10, the ruling).
fn pests(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = history::sacrificed_creatures_power(g, item.object).max(0) as u32;
    tokens::create(g, item.controller, &tokens::PEST, x)?;
    Ok(())
}

/// "As an additional cost to cast this spell, sacrifice a creature." (CR 118.8, 601.2h)
pub static CARD: CardDef = CardDef {
    spell: spell(&[], pests),
    additional_cost: Some(Cost::sacrifice(1, targets::filters::creature)),
    ..oracle::TEND_THE_PESTS
};

pub static EXTRA: &[&CardDef] = &[&tokens::PEST];
