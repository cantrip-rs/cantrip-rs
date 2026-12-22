use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "When this creature enters, create a 3/3 green Dinosaur creature token with trample." (CR 603.6a, 701.7, 111.1.)
fn create_a_dinosaur(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::GREEN_DINOSAUR_TRAMPLE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    labels: &[
        "Trample",
    ],
    abilities: &[
        triggered(
        THIS_ENTERS,
        create_a_dinosaur,
        "When this creature enters, create a 3/3 green Dinosaur creature token with trample.",
    ),
    ],
    ..oracle::CRESTED_HERDCALLER
};

pub static EXTRA: &[&CardDef] = &[&tokens::GREEN_DINOSAUR_TRAMPLE];
