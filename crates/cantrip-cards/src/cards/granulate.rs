use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Destroy each nonland artifact with mana value 4 or less." (CR 701.8, 202.3, 205.2b): an artifact that is also a land is spared; a
/// creature that is an artifact is not spared by that. Every match goes at once, whoever controls it.
fn effect(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| {
            let chars = g.chars(id);
            chars.is(CardType::Artifact) && !chars.is(CardType::Land) && g.mana_value(id) <= 4
        })
        .collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ..oracle::GRANULATE
};
