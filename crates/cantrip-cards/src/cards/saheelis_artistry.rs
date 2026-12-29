use cantrip_api::*;
use cantrip_mechanics::{copy, targets};
use cantrip_oracle as oracle;

/// "Create a token that's a copy of target creature, except it's an artifact in addition to its other types" (CR 707.9b): the artifact
/// type is part of the token's copiable values.
fn copy_the_creature_as_an_artifact(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = targets::object(g, item, 0) {
        let values = g.copiable_values(creature).with_type(CardType::Artifact);
        g.create_token_copies_of(values, item.controller, 1)?;
    }
    Ok(())
}

/// "Choose one or both" (CR 700.2d): carried out in the order printed (CR 608.2c), so the second mode's token is made after the first's.
static MODAL: ModalDef = modes(&[
    mode(copy::create_token_copy_of_target, "Create a token that's a copy of target artifact.").targets(&[targets::ARTIFACT]),
    mode(copy_the_creature_as_an_artifact, "Create a token that's a copy of target creature, except it's an artifact in addition to its other types.")
        .targets(&[targets::CREATURE]),
])
.choose(1, 2);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::SAHEELIS_ARTISTRY };
