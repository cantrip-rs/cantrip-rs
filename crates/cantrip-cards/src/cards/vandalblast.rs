use cantrip_api::*;
use cantrip_mechanics::{overload, targets};
use cantrip_oracle as oracle;

/// Destroy target artifact you don't control. Overloaded (CR 702.96a), destroy each artifact you don't control.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let artifacts = overload::affected(g, item, |chars, controller| chars.is(CardType::Artifact) && controller != item.controller);
    g.destroy_all(&artifacts);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_YOU_DONT_CONTROL], effect),
    overload: Some(mana("{4}{R}")),
    ..oracle::VANDALBLAST
};
