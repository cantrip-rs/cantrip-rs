use cantrip_api::*;
use cantrip_mechanics::{choose, effects, greatest_power, library, players, select, triggers};
use cantrip_oracle as oracle;

/// "+1: You lose 1 life. Look at the top three cards of your library. Put one of them into your hand and the rest into your
/// graveyard." (CR 701.20e)
fn plus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.lose_life(item.controller, 1);
    g.end_sentence();
    library::look_at_top_take_one_rest_to_graveyard(g, item.controller, item.object, 3)
}

fn opponents_in_turn_order(g: &dyn Game, item: &StackItem) -> Vec<PlayerId> {
    g.state().apnap().filter(|&p| p != item.controller).collect()
}

/// "−3: Each opponent sacrifices a creature with the greatest power among creatures that player controls." (CR 101.4, 701.21a)
fn minus_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents = opponents_in_turn_order(g, item);
    greatest_power::sacrifice_one_with_the_greatest_power(g, item.object, &opponents)?;
    Ok(())
}

/// "−8: Each opponent may discard a card. If they don't, they lose 3 life. Repeat this process six more times." (CR 101.4, 608.2c): in
/// each of the seven rounds the opponents choose in turn order, each told only whether those before chose a card; the cards chosen are
/// discarded together, and then those who discarded none - with an empty hand too - lose 3 life together (the rulings).
fn minus_eight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    for _ in 0..7 {
        let opponents = opponents_in_turn_order(g, item);
        let mut discards = Vec::new();
        let mut losses = Vec::new();
        players::each_in_turn(g, &opponents, |g, opponent| {
            let hand = g.state().zone(Zone::hand(opponent)).to_vec();
            let chosen = choose::select(g, opponent, item.object, Purpose::Discard, hand, select::cards(select::up_to(1)))?;
            if chosen.is_empty() {
                losses.push(Together::Life { player: opponent, amount: -3 });
            }
            discards.extend(chosen);
            Ok(())
        })?;
        g.discard_together(&discards);
        g.end_sentence();
        g.together(&losses);
        g.end_sentence();
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::MAGECRAFT,
            effects::each_opponent_loses_life_you_gain_life::<2>,
            "Magecraft \u{2014} Whenever you cast or copy an instant or sorcery spell, each opponent loses 2 life and you gain 2 life.",
        ),
        ability(loyalty(1), plus_one, "+1: You lose 1 life. Look at the top three cards of your library. Put one of them into your hand and the rest into your graveyard."),
        ability(loyalty(-3), minus_three, "\u{2212}3: Each opponent sacrifices a creature with the greatest power among creatures that player controls."),
        ability(loyalty(-8), minus_eight, "\u{2212}8: Each opponent may discard a card. If they don't, they lose 3 life. Repeat this process six more times."),
    ],
    ..oracle::PROFESSOR_ONYX
};
