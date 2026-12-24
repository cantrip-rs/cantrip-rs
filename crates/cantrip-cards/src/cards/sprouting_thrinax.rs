use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, create three 1/1 green Saproling creature tokens." (CR 111.1): three tokens, under the controller
/// it had as it died (CR 603.10a).
fn create_three_saprolings(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SAPROLING, 3)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        create_three_saprolings,
        "When this creature dies, create three 1/1 green Saproling creature tokens.",
    )],
    ..oracle::SPROUTING_THRINAX
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
