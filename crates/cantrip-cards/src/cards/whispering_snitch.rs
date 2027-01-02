use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "this creature deals 1 damage to each opponent and you gain 1 life" (CR 120.3, 119.3): the damage and the life from one helper,
/// the life gained whether or not the damage is dealt (CR 608.2c).
fn deal_1_to_each_opponent_and_gain_1_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_opponent_and_gain_life(g, item, 1)
}

/// "Whenever you surveil for the first time each turn" (CR 701.25d, 603.2): you surveilled, and no surveil of yours was recorded
/// earlier this turn - the history is as it was just before this event, so it holds the earlier ones only. A later surveil in the
/// same turn is not a match (CR 603.2: the first surveil is the trigger event, not a limit on how often it triggers).
fn you_surveil_for_the_first_time_each_turn(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::you_surveil(q, me, event)?;
    if q.history().any(EventQuery::kind(EventMask::SURVEILLED).player(me.controller).this_turn()) {
        None
    } else {
        Some(fired)
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SURVEILLED, you_surveil_for_the_first_time_each_turn).for_the_first_time(),
        deal_1_to_each_opponent_and_gain_1_life,
        "Whenever you surveil for the first time each turn, this creature deals 1 damage to each opponent and you gain 1 life.",
    )],
    ..oracle::WHISPERING_SNITCH
};
