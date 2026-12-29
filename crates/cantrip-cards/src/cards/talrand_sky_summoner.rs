use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a 2/2 blue Drake creature token with flying." (CR 111.1, 111.4).
fn create_a_drake(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::DRAKE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::INSTANT_OR_SORCERY_YOU_CAST,
        create_a_drake,
        "Whenever you cast an instant or sorcery spell, create a 2/2 blue Drake creature token with flying.",
    )],
    ..oracle::TALRAND_SKY_SUMMONER
};

pub static EXTRA: &[&CardDef] = &[&tokens::DRAKE];
