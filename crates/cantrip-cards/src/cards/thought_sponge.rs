use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "This creature enters with a number of +1/+1 counters on it equal to the greatest number of cards an opponent has drawn this
/// turn." (CR 614.1c, 122.1, 121.1): counted as it enters, from the draws of each opponent this turn, the greatest of them. An
/// opponent who has left the game since is counted too (CR 800.4i; the ruling of 2019-08-23).
fn enters_with_a_counter_per_card_an_opponent_drew(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let greatest = g.state().opponents_ever(entering.controller).map(|p| g.history().drawn(p)).max().unwrap_or(0);
    entering.counters[CounterKind::PlusOne as usize] += greatest as i32;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters_with_a_counter_per_card_an_opponent_drew),
    abilities: &[triggered(
        triggers::THIS_DIES,
        effects::draw_cards_equal_to_this_power,
        "When this creature dies, draw cards equal to its power.",
    )],
    ..oracle::THOUGHT_SPONGE
};
