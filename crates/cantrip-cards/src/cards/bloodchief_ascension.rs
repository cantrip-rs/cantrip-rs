use cantrip_api::*;
use cantrip_mechanics::effects::{self, ask_may};
use cantrip_mechanics::triggers::{CARD_PUT_INTO_AN_OPPONENTS_GRAVEYARD, EACH_END_STEP};
use cantrip_oracle as oracle;

/// The intervening "if an opponent lost 2 or more life this turn" (CR 603.4, 119.3): one opponent's total loss of the whole
/// turn, whether or not this enchantment was there for it and whatever they gained since; two opponents losing 1 each are not
/// enough. Checked as the end step begins and again as the ability resolves.
fn an_opponent_lost_two_or_more_life(q: &dyn Query, asker: &Asker) -> bool {
    q.state().opponents_ever(asker.controller).any(|opponent| q.history().life_lost(opponent) >= 2)
}

/// The intervening "if this enchantment has three or more quest counters on it" (CR 603.4), checked as the card is put into the
/// graveyard and again as the ability resolves.
fn three_quest_counters(q: &dyn Query, asker: &Asker) -> bool {
    q.state().obj(asker.source).counters(CounterKind::Quest) >= 3
}

const LOSE_LIFE: Question = Question::new("DrainTwo", "have that player lose 2 life?", "", "Drain 2", "Don't");

/// "You may have that player lose 2 life. If you do, you gain 2 life" (CR 119.3, 118.12): "if you do" asks whether the choice
/// was made, not how much was actually lost. A player who has left the game is not made to lose life.
fn drain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    if ask_may(g, item.controller, item.object, Purpose::Ask(&LOSE_LIFE))? {
        g.lose_life(player, 2);
        g.end_sentence();
        g.gain_life(item.controller, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            EACH_END_STEP,
            effects::may_put_a_counter_on_this::<{ CounterKind::Quest as usize }>,
            "At the beginning of each end step, if an opponent lost 2 or more life this turn, you may put a quest counter on this enchantment.",
        )
        .condition(an_opponent_lost_two_or_more_life),
        triggered(
            CARD_PUT_INTO_AN_OPPONENTS_GRAVEYARD,
            drain,
            "Whenever a card is put into an opponent's graveyard from anywhere, if this enchantment has three or more quest counters on it, you may have that player lose 2 life. If you do, you gain 2 life.",
        )
        .condition(three_quest_counters),
    ],
    ..oracle::BLOODCHIEF_ASCENSION
};
