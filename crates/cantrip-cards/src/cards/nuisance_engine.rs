use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// The 0/1 colorless Pest artifact creature token with no abilities (CR 111.4). Nuisance Engine makes it, so it lives here.
pub static PEST_0_1: CardDef = CardDef {
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    power: Some(0),
    toughness: Some(1),
    ..token!(Pest)
};

/// "Create a 0/1 colorless Pest artifact creature token" (CR 111.1): one token under the controller of the ability.
fn create_a_pest(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &PEST_0_1, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}, {T}"), create_a_pest, "{2}, {T}: Create a 0/1 colorless Pest artifact creature token.")],
    ..oracle::NUISANCE_ENGINE
};

pub static EXTRA: &[&CardDef] = &[&PEST_0_1];
