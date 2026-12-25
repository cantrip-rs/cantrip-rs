use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::THIS_DIES};
use cantrip_oracle as oracle;

/// "When this creature dies, create a 1/1 colorless Phyrexian Myr artifact creature token." (CR 603.6c, 111.1): one token, made
/// for the controller of the dead creature as the ability resolves. The creature is no longer on the battlefield, so the token
/// is not linked to it.
fn create_phyrexian_myr(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &PHYREXIAN_MYR, 1)?;
    Ok(())
}

/// The 1/1 colorless Phyrexian Myr artifact creature token that Myr Sire makes (CR 111.1). Only Myr Sire prints this token.
static PHYREXIAN_MYR: CardDef = CardDef {
    colors: Some(ColorSet::NONE),
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    ..token!(Phyrexian Myr)
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        create_phyrexian_myr,
        "When this creature dies, create a 1/1 colorless Phyrexian Myr artifact creature token.",
    )],
    ..oracle::MYR_SIRE
};

pub static EXTRA: &[&CardDef] = &[&PHYREXIAN_MYR];
