use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_mechanics::triggers::{PUT_INTO_A_GRAVEYARD_FROM_ANYWHERE, THIS_DIES};
use cantrip_oracle as oracle;

/// "When this creature dies, create three 5/5 green Wurm creature tokens with trample."
fn three_wurms(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::WURM_5_5_TRAMPLE, 3)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_DIES, three_wurms, "When this creature dies, create three 5/5 green Wurm creature tokens with trample."),
        triggered(PUT_INTO_A_GRAVEYARD_FROM_ANYWHERE, effects::shuffle_this_into_its_owners_library, "When Worldspine Wurm is put into a graveyard from anywhere, shuffle it into its owner's library."),
    ],
    ..oracle::WORLDSPINE_WURM
};

pub static EXTRA: &[&CardDef] = &[&tokens::WURM_5_5_TRAMPLE];
