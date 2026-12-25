use cantrip_api::*;
use cantrip_mechanics::{copy, targets, tokens};
use cantrip_oracle as oracle;

fn create_two_golems(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::GOLEM, 2)?;
    Ok(())
}

/// "Each other artifact you control becomes a copy of that artifact until end of turn" (CR 707.2, 611.2c).
fn your_other_artifacts_become_copies(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(original) = targets::object(g, item, 0) else { return Ok(()) };
    copy::each_other_becomes_a_copy(g, item, original, CardType::Artifact, Some(item.controller), |copied| copied);
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(create_two_golems, "Create two 3/3 colorless Golem artifact creature tokens."),
    mode(your_other_artifacts_become_copies, "Choose target artifact you control. Each other artifact you control becomes a copy of that artifact until end of turn.")
        .targets(&[targets::ARTIFACT_YOU_CONTROL]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::MASTERFUL_REPLICATION };

pub static EXTRA: &[&CardDef] = &[&tokens::GOLEM];
