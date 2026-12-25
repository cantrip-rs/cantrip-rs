use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// The 2/2 colorless Shapeshifter creature token with changeling (CR 702.73a). Birthing Boughs makes it, so it lives here.
pub static SHAPESHIFTER_2_2: CardDef = CardDef {
    power: Some(2),
    toughness: Some(2),
    ..tokens::SHAPESHIFTER
};

/// "Create a 2/2 colorless Shapeshifter creature token with changeling" (CR 111.1): one token under the ability's controller.
fn create_a_shapeshifter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &SHAPESHIFTER_2_2, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{4}, {T}"),
        create_a_shapeshifter,
        "{4}, {T}: Create a 2/2 colorless Shapeshifter creature token with changeling. (It is every creature type.)",
    )],
    ..oracle::BIRTHING_BOUGHS
};

pub static EXTRA: &[&CardDef] = &[&SHAPESHIFTER_2_2];
