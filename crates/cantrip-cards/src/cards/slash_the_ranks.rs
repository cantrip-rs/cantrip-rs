use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Destroy all creatures and planeswalkers except for commanders." (CR 701.8a, 903.3): all of them at the same time. Being a commander
/// is a mark on the card, so one is spared whoever controls it and whoever it is a commander of.
fn effect(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| !g.obj(id).commander && (g.chars(id).is(CardType::Creature) || g.chars(id).is(CardType::Planeswalker)))
        .collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ..oracle::SLASH_THE_RANKS
};
