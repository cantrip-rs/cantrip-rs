use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create two 2/2 blue Drake creature tokens with flying." (CR 111.1, 111.4).
fn create_two_drakes(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::DRAKE, 2)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], create_two_drakes), ..oracle::TALRANDS_INVOCATION };

pub static EXTRA: &[&CardDef] = &[&tokens::DRAKE];
