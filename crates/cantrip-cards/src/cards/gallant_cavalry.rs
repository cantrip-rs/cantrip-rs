use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Create a 2/2 white Knight creature token with vigilance" (CR 111.2, 702.20).
fn create_a_knight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::KNIGHT, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    labels: &[
        "Vigilance (Attacking doesn't cause this creature to tap.)",
    ],
    abilities: &[
        triggered(THIS_ENTERS, create_a_knight, "When this creature enters, create a 2/2 white Knight creature token with vigilance."),
    ],
    ..oracle::GALLANT_CAVALRY
};

pub static EXTRA: &[&CardDef] = &[&tokens::KNIGHT];
