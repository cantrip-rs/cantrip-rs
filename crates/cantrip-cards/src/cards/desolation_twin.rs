use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::CAST_THIS_SPELL};
use cantrip_oracle as oracle;

/// "When you cast this spell, create a 10/10 colorless Eldrazi creature token." (CR 603.2, 601.2i, 111.1): a trigger from the stack,
/// so it resolves before the spell does and also when the spell is countered.
fn create_a_10_10_eldrazi(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::ELDRAZI_10_10, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        CAST_THIS_SPELL,
        create_a_10_10_eldrazi,
        "When you cast this spell, create a 10/10 colorless Eldrazi creature token.",
    )],
    ..oracle::DESOLATION_TWIN
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_10_10];
