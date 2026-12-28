use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Destroy all nonartifact permanents." (CR 701.8a): every permanent that is not an artifact, whoever controls it, destroyed at once; an
/// artifact that is also another type is an artifact.
fn destroy_all_nonartifact_permanents(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| !g.chars(id).is(CardType::Artifact)).collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], destroy_all_nonartifact_permanents), ..oracle::SOULSCOUR };
