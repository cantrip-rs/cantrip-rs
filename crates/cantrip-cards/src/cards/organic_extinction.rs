use cantrip_api::*;
use cantrip_mechanics::effects::creatures_on_the_battlefield;
use cantrip_oracle as oracle;

/// "Destroy all nonartifact creatures." Every creature on the battlefield as the spell resolves that is not an artifact
/// then - its types read through the layers, so a creature made an artifact by an effect is spared and one that lost the
/// type is not (CR 608.2c, 613.1d) - whoever controls it, destroyed at once (CR 701.8a, 101.4); indestructible and
/// regeneration are the verb's business. Improvise is the core's, from the card's characteristics (CR 702.126a).
fn destroy_all_nonartifact_creatures(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> = creatures_on_the_battlefield(g).into_iter().filter(|&id| !g.chars(id).is(CardType::Artifact)).collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], destroy_all_nonartifact_creatures),
    ..oracle::ORGANIC_EXTINCTION
};
