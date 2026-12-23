use cantrip_api::*;
use cantrip_mechanics::{library, power_up};
use cantrip_oracle as oracle;

/// "Put two +1/+1 counters on Molly Hayes. Exile the top card of your library. Until the end of your next turn, you may play that
/// card." (CR 122.1, 701.13a, 608.2c): one thing after the other, the counters first. With Molly Hayes gone the counters go nowhere
/// (CR 400.7) and the card is still exiled. Playing it follows the usual timing, a land as the turn's land play (CR 305.1).
fn counters_and_exile(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::PlusOne, 2);
    g.end_sentence();
    library::exile_top_play_until_end_of_next_turn(g, item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[power_up::ability(
        cost("{5}{R}"),
        counters_and_exile,
        "Power-up \u{2014} {5}{R}: Put two +1/+1 counters on Molly Hayes. Exile the top card of your library. Until the end of your next turn, you may play that card. (Activate each power-up ability only once. Reduce the cost by her mana cost if she entered this turn.)",
    )],
    ..oracle::MOLLY_HAYES_RUNAWAY
};
