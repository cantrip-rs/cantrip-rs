use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("InvigoratingBoon", "put a +1/+1 counter on the target creature?", "", "Put a counter", "Don't");

/// "Whenever a player cycles a card" (CR 702.29c, 603.2): any player's cycling, the card's controller or not, each time one happens
/// (`Event::Cycled` names the card and the player who cycled it). The card cycled is not what matters.
fn a_player_cycles_a_card(_: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    if matches!(event, Event::Cycled { .. }) { Fired::PLAIN } else { None }
}

/// "You may put a +1/+1 counter on target creature" (CR 608.2d) as the ability resolves: its controller is asked, and the
/// counter goes on the target only if they say yes and it is still a legal target (CR 608.2b).
fn may_put_a_counter_on_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    effects::plus_one_counter_on_target(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(when_asked(EventMask::CYCLED, a_player_cycles_a_card), may_put_a_counter_on_target, "Whenever a player cycles a card, you may put a +1/+1 counter on target creature.")
        .targets(&[targets::CREATURE])],
    ..oracle::INVIGORATING_BOON
};
