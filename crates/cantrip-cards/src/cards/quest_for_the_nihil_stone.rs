use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

const LOSE_FIVE: Question = Question::new("DrainFive", "have that player lose 5 life?", "", "Drain 5", "Don't");

/// The intervening "if that player has no cards in hand and this enchantment has two or more quest counters on it" (CR 603.4): the
/// player whose upkeep it is has an empty hand, and the enchantment holds two quest counters. Checked as the upkeep begins and again
/// as the ability resolves.
fn that_player_has_no_cards_and_two_quest_counters(q: &dyn Query, asker: &Asker) -> bool {
    q.state().zone(Zone::hand(q.state().turn.active)).len() == 0 && q.state().obj(asker.source).counters(CounterKind::Quest) >= 2
}

/// "You may have that player lose 5 life" (CR 119.3, 118.12): the opponent whose upkeep it is, the subject, loses it on yes.
fn you_may_have_that_player_lose_5_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&LOSE_FIVE))? {
        g.lose_life(player, 5);
    }
    Ok(())
}

/// Enchantment: "Whenever an opponent discards a card, you may put a quest counter on this enchantment" (CR 603.2): once per card
/// discarded, the same shared filter Liliana's Caress uses. "At the beginning of each opponent's upkeep, if that player has no cards
/// in hand and this enchantment has two or more quest counters on it, you may have that player lose 5 life" (CR 603.4, 119.3).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::AN_OPPONENT_DISCARDS_ABOUT_THE_PLAYER,
            effects::may_put_a_counter_on_this::<{ CounterKind::Quest as usize }>,
            "Whenever an opponent discards a card, you may put a quest counter on this enchantment.",
        ),
        triggered(
            triggers::EACH_OPPONENTS_UPKEEP,
            you_may_have_that_player_lose_5_life,
            "At the beginning of each opponent's upkeep, if that player has no cards in hand and this enchantment has two or more quest counters on it, you may have that player lose 5 life.",
        )
        .condition(that_player_has_no_cards_and_two_quest_counters),
    ],
    ..oracle::QUEST_FOR_THE_NIHIL_STONE
};
