use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, effects, triggers};
use cantrip_oracle as oracle;

/// "You win the game if there are twenty or more counters on it or you have twenty or more cards in hand" (CR 104.2b): the text has
/// no intervening "if", so the trigger always goes on the stack and both checks are made as it resolves.
fn win_with_twenty_counters_or_cards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let counters = effects::counters_on(g, item.object);
    let held = cards_in_hand(g, item.controller);
    if counters >= 20 || held >= 20 {
        effects::you_win_the_game(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ATTACKERS_DECLARED, triggers::you_attack_with_at_least::<2>),
            effects::plus_one_counter_on_this_and_draw_a_card,
            "Whenever you attack with two or more creatures, put a +1/+1 counter on this creature and draw a card.",
        ),
        triggered(
            triggers::THIS_ATTACKS,
            win_with_twenty_counters_or_cards,
            "Whenever this creature attacks, you win the game if there are twenty or more counters on it or you have twenty or more cards in hand.",
        ),
    ],
    play_rules: &[PlayRule::MaximumHandSize(Some(20))],
    ..oracle::TWENTY_TOED_TOAD
};
