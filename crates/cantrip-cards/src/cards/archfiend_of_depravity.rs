use cantrip_api::*;
use cantrip_mechanics::{choose, select, triggers::EACH_OPPONENTS_END_STEP};
use cantrip_oracle as oracle;

/// "That player chooses up to two creatures they control, then sacrifices the rest" (CR 608.2d, 701.21a): the opponent whose end
/// step it is (the trigger's subject, fixed as it triggered) chooses up to two creatures from those they control; every other
/// creature they control is sacrificed. Creatures the player does not control are not touched.
fn that_player_keeps_up_to_two_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let creatures: Vec<ObjectId> = g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    let kept = choose::select(g, player, item.object, Purpose::Keep, creatures.clone(), select::creature_permanents(select::up_to(2)))?;
    let doomed: Vec<(PlayerId, ObjectId)> = creatures.into_iter().filter(|id| !kept.contains(id)).map(|id| (player, id)).collect();
    g.sacrifice_each(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        EACH_OPPONENTS_END_STEP,
        that_player_keeps_up_to_two_creatures,
        "At the beginning of each opponent's end step, that player chooses up to two creatures they control, then sacrifices the rest.",
    )],
    ..oracle::ARCHFIEND_OF_DEPRAVITY
};
