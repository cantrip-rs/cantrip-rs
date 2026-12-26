use cantrip_api::*;
use cantrip_mechanics::statics::{plus_pt, your_of_subtype};
use cantrip_mechanics::{lands, tokens, triggers, vanishing};
use cantrip_oracle as oracle;

/// "When this creature enters, create four 1/1 green Squirrel creature tokens." (CR 111.1): all four made at once.
fn create_four_squirrels(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SQUIRREL, 4)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(vanishing::enters::<3>),
    abilities: &[
        vanishing::UPKEEP,
        vanishing::LAST_REMOVED,
        triggered(triggers::THIS_ENTERS, create_four_squirrels, "When this creature enters, create four 1/1 green Squirrel creature tokens."),
    ],
    statics: &[static_ability(Layer::PtModify, your_of_subtype::<{ lands::sub(Subtype::Squirrel) }>, plus_pt::<1, 1>, "Squirrels you control get +1/+1.")],
    ..oracle::DEEP_FOREST_HERMIT
};

pub static EXTRA: &[&CardDef] = &[&tokens::SQUIRREL];
