use cantrip_api::*;
use cantrip_mechanics::{effects, library, select, targets, tokens};
use cantrip_oracle as oracle;

fn two_powerstones(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_by_rule(g, item.controller, &tokens::POWERSTONE, 2, true)?;
    Ok(())
}

fn find_an_artifact(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_battlefield(g, item.controller, item.object, select::ARTIFACT_CARD, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), two_powerstones, "+1: Create two tapped Powerstone tokens."),
        // X target artifacts: the slot is counted by the X announced, and asked once it is (CR 601.2b-c).
        ability(loyalty_minus_x(), effects::untap_targets, "\u{2212}X: Untap X target artifacts.").targets(&[targets::ARTIFACT.counted()]),
        ability(loyalty(-6), find_an_artifact, "\u{2212}6: Search your library for an artifact card, put it onto the battlefield, then shuffle."),
    ],
    ..oracle::DYFED_THE_GUIDING_HAND
};

pub static EXTRA: &[&CardDef] = &[&tokens::POWERSTONE];
