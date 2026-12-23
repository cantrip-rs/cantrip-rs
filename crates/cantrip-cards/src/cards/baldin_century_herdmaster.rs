use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, pump, targets, triggers};
use cantrip_oracle as oracle;

/// "During your turn, each creature assigns combat damage equal to its toughness rather than its power" (CR 510.1a, 604.1):
/// every creature, the opponents' too, while Baldin's controller is the active player (CR 102.1). Asked again whenever combat
/// damage is assigned, so it holds only during that turn.
fn each_creature_during_your_turn(q: &dyn Query, asker: &Asker, _creature: ObjectId) -> bool {
    q.state().turn.active == asker.controller
}

/// "Whenever Baldin attacks, up to one hundred target creatures each get +0/+X until end of turn, where X is the number of cards
/// in your hand" (CR 611.2c): X is counted once as the ability resolves, and every target still legal then is pumped (CR 608.2b).
fn targets_get_plus_x_toughness(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = cards_in_hand(g, item.controller) as i32;
    let creatures = targets::legal_objects(g, item);
    g.one_instruction(&mut |g| {
        for &creature in &creatures {
            pump(g, item.object, creature, 0, x);
        }
        Ok(())
    })
}

pub static CARD: CardDef = CardDef {
    damage_by_toughness: &[each_creature_during_your_turn],
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        targets_get_plus_x_toughness,
        "Whenever Baldin attacks, up to one hundred target creatures each get +0/+X until end of turn, where X is the number of cards in your hand.",
    )
    .targets(&[targets::CREATURE.between(0, 100)])],
    ..oracle::BALDIN_CENTURY_HERDMASTER
};
