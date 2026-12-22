use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create a 1/1 colorless Spirit creature token" (CR 111.1), whichever spell has the text (CR 702.47c).
fn create_1_1_colorless_spirit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SPIRIT_1_1_COLORLESS, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], create_1_1_colorless_spirit),
    splice: Some(Splice::onto_arcane(cost("{W}"))),
    ..oracle::SPIRITUAL_VISIT
};

pub static EXTRA: &[&CardDef] = &[&tokens::SPIRIT_1_1_COLORLESS];
