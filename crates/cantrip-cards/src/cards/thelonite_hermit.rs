use cantrip_api::*;
use cantrip_mechanics::{lands, morph, statics, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create four 1/1 green Saproling creature tokens" (CR 111.1), together.
fn create_four_saprolings(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SAPROLING, 4)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{3}{G}{G}")), "Morph {3}{G}{G}")],
    statics: &[static_ability(
        Layer::PtModify,
        statics::all_of_subtype::<{ lands::sub(Subtype::Saproling) }>,
        statics::plus_pt::<1, 1>,
        "All Saprolings get +1/+1.",
    )],
    abilities: &[triggered(
        triggers::THIS_TURNED_FACE_UP,
        create_four_saprolings,
        "When this creature is turned face up, create four 1/1 green Saproling creature tokens.",
    )],
    ..oracle::THELONITE_HERMIT
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
