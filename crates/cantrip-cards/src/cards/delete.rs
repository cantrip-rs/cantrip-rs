use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Delete deals X damage to each nonartifact creature and each player": one event for the creatures that aren't artifacts as the
/// spell resolves and for every player (CR 120.3, 608.2h). X is the value announced as it was cast (CR 107.3a).
fn delete(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature_where_and_each_player(g, item, item.x, |g, id| !g.chars(id).types.has(CardType::Artifact));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], delete),
    ..oracle::DELETE
};
