use cantrip_api::*;
use cantrip_mechanics::{overload, targets};
use cantrip_oracle as oracle;

/// "Choose target artifact creature you control. For each creature chosen this way, create a token that's a copy of it." Overloaded
/// (CR 702.96a), each artifact creature you control is chosen as the spell resolves. The tokens are copies of the creatures as they
/// are then (CR 707.2), created together, so each sees the others enter (CR 603.6a). A creature that is no longer a legal target is
/// not copied (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let chosen = overload::affected(g, item, |chars, controller| {
        chars.is(CardType::Artifact) && chars.is(CardType::Creature) && controller == you
    });
    let copies: Vec<(Copiable, PlayerId)> = chosen.into_iter().map(|id| (g.copiable_values(id), you)).collect();
    g.create_token_copies_together(&copies)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_CREATURE_YOU_CONTROL], effect),
    overload: Some(mana("{6}{U}")),
    ..oracle::MARCH_OF_PROGRESS
};
