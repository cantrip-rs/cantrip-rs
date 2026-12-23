use cantrip_api::*;
use cantrip_mechanics::{library, triggers::THIS_DIES};
use cantrip_oracle as oracle;

/// "When this creature dies, it deals 7 damage to a creature an opponent controls chosen at random" (CR 603.10a, 120.3, 608.2h):
/// the candidates are the creatures the opponents control as the trigger resolves, and the choice is random among them. Nothing
/// is chosen when no opposing creature is on the battlefield. The source is the creature as it last existed (CR 113.7a).
fn dies_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let mut creatures: Vec<ObjectId> = Vec::new();
    for player in opponents {
        for id in g.permanents_of(player) {
            if g.chars(id).is(CardType::Creature) {
                creatures.push(id);
            }
        }
    }
    if let Some(victim) = library::random_of(g, &creatures) {
        g.damage(item.object, Target::Object(victim), 7);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_DIES, dies_damage, "When this creature dies, it deals 7 damage to a creature an opponent controls chosen at random.")],
    ..oracle::CINDERHEART_GIANT
};
