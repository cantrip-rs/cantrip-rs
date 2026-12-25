use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, tokens, triggers::THIS_DIES};
use cantrip_oracle as oracle;

/// "When this creature dies, create a 6/12 colorless Construct artifact creature token with trample." (CR 603.6c, 111.1): one
/// token for the controller of the dead creature. Its cost reduction is `cost_reduction::for_each_attacking_creature` (CR 601.2f).
fn create_construct(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::CONSTRUCT_6_12_TRAMPLE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[cost_reduction::for_each_attacking_creature],
    abilities: &[triggered(
        THIS_DIES,
        create_construct,
        "When this creature dies, create a 6/12 colorless Construct artifact creature token with trample.",
    )],
    ..oracle::ANCIENT_STONE_IDOL
};

pub static EXTRA: &[&CardDef] = &[&tokens::CONSTRUCT_6_12_TRAMPLE];
