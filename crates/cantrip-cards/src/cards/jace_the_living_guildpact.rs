use cantrip_api::*;
use cantrip_mechanics::{effects, library, shuffle_hands_and_graveyards_in, targets};
use cantrip_oracle as oracle;

/// "Each player shuffles their hand and graveyard into their library. You draw seven cards" (CR 701.24, 121.1): only you draw.
fn shuffle_all_in_and_draw_seven(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    shuffle_hands_and_graveyards_in(g, &players);
    g.end_sentence();
    g.draw(item.controller, 7);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), library::look_at_top_two_put_one_into_your_graveyard, "+1: Look at the top two cards of your library. Put one of them into your graveyard."),
        ability(loyalty(-3), effects::return_first_target_to_hand, "\u{2212}3: Return another target nonland permanent to its owner's hand.")
            .targets(&[target(targets::other_nonland_permanent_filter)]),
        ability(loyalty(-8), shuffle_all_in_and_draw_seven, "\u{2212}8: Each player shuffles their hand and graveyard into their library. You draw seven cards."),
    ],
    ..oracle::JACE_THE_LIVING_GUILDPACT
};
