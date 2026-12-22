use cantrip_api::*;
use cantrip_mechanics::{suspend, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature an opponent controls. That player loses 3 life. Exile Suspended Sentence with three time counters on
/// it." (CR 701.8a, 119.3). The player who loses the life is the creature's controller as it was destroyed (CR 608.2h), read
/// first. The exile is the card's last instruction (CR 608.2c). An illegal target fizzles the spell (CR 608.2b): nothing
/// happens and the card is not exiled.
fn destroy_and_exile(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else {
        return Ok(());
    };
    let controller = g.controller(creature);
    g.destroy(creature);
    g.lose_life(controller, 3);
    g.end_sentence();
    suspend::exile_with_time_counters(g, item.object, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_AN_OPPONENT_CONTROLS], destroy_and_exile),
    abilities: &[suspend::ability(mana("{1}{B}"), "Suspend 3\u{2014}{1}{B}")],
    suspend: Some(SuspendDef { count: 3, cost: mana("{1}{B}") }),
    ..oracle::SUSPENDED_SENTENCE
};
