use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, create a 5/5 green Wurm creature token with trample." (CR 603.6a, 701.7, 111.1.)
fn create_a_wurm(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::WURM_5_5_TRAMPLE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    labels: &["Trample"],
    abilities: &[triggered(THIS_ENTERS, create_a_wurm, "When this creature enters, create a 5/5 green Wurm creature token with trample.")],
    ..oracle::ARMADA_WURM
};

pub static EXTRA: &[&CardDef] = &[&tokens::WURM_5_5_TRAMPLE];
