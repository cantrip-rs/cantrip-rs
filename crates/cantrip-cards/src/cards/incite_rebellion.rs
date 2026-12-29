use cantrip_api::*;
use cantrip_oracle as oracle;

/// "For each player, Incite Rebellion deals damage to that player and each creature that player controls equal to the number of
/// creatures they control" (CR 120.2, 608.2h): the creatures are counted before any damage is dealt, and all of it, to every player
/// and creature, is one damage event.
fn damage_by_their_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut damage: Vec<(ObjectId, Target, u32)> = Vec::new();
    for player in g.state().apnap() {
        let creatures: Vec<ObjectId> = g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
        let count = creatures.len() as u32;
        damage.push((item.object, Target::Player(player), count));
        damage.extend(creatures.into_iter().map(|id| (item.object, Target::Object(id), count)));
    }
    g.damage_together(&damage);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], damage_by_their_creatures), ..oracle::INCITE_REBELLION };
