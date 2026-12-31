use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{2}, Sacrifice this artifact: It deals 2 damage to each attacking creature without flying." The attacking creatures are read
/// as the ability resolves, since a creature removed from combat stops attacking (CR 506.4). The artifact is sacrificed as a
/// cost, so the damage source is its last known information (CR 113.7a); all damage is dealt at once.
fn damage_each_attacker_without_flying(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let attackers: Vec<ObjectId> = g
        .state()
        .attackers
        .iter()
        .map(|a| a.id)
        .filter(|&id| g.chars(id).is(CardType::Creature) && !g.chars(id).keywords.has(Keyword::Flying))
        .collect();
    let hits: Vec<(ObjectId, Target, u32)> = attackers.into_iter().map(|id| (item.object, Target::Object(id), 2)).collect();
    if !hits.is_empty() {
        g.damage_together(&hits);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}").and(SACRIFICE_THIS),
        damage_each_attacker_without_flying,
        "{2}, Sacrifice this artifact: It deals 2 damage to each attacking creature without flying.",
    )],
    ..oracle::LEONIN_BLADETRAP
};
