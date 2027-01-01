use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create a 5/5 green Wurm creature token with trample." (CR 111.1, 701.7a)
fn create_a_wurm(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::WURM_5_5_TRAMPLE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], create_a_wurm), ..oracle::ADVENT_OF_THE_WURM };

pub static EXTRA: &[&CardDef] = &[&tokens::WURM_5_5_TRAMPLE];
