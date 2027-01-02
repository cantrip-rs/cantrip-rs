use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Tap all creatures without flying." (CR 701.26a): every creature without flying as the spell resolves, whoever controls it,
/// tapped together.
fn effect(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.chars(id).is(CardType::Creature) && !g.chars(id).keywords.has(Keyword::Flying))
        .collect();
    g.tap_together(&creatures);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::DELUGE };
