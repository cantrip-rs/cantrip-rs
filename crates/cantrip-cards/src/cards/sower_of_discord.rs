use cantrip_api::*;
use cantrip_mechanics::choose;
use cantrip_oracle as oracle;

/// "As this creature enters, choose two players." (`choose::two_players_as_enters`).
fn choose_two_players(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    choose::two_players_as_enters(g, entering, "is one of the two chosen players")
}

/// "Whenever damage is dealt to one of the chosen players" (CR 120.2, 603.2c, 607.2d).
fn damage_to_a_chosen_player(q: &dyn Query, me: &Asker, dealt: &DamageDealt) -> bool {
    let Target::Player(hurt) = dealt.target else { return false };
    q.state().chosen_player_pair(q.linked_to(me)).is_some_and(|pair| pair.contains(&hurt))
}

/// "The other chosen player also loses that much life." (CR 119.3, 608.2h): life loss, not damage; the pair is this creature's,
/// as it last existed if it has left.
fn the_other_loses_that_much(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(hurt) = item.subject.player() else { return Ok(()) };
    let pair = g.state().chosen_player_pair(g.text_linked(item.object));
    let Some([first, second]) = pair else { return Ok(()) };
    let other = if first == hurt { second } else { first };
    if g.state().in_game(other) {
        g.lose_life(other, item.matched_damage_amount() as i32);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(choose_two_players),
    abilities: &[triggered(
        when_dealt_damage(damage_to_a_chosen_player),
        the_other_loses_that_much,
        "Whenever damage is dealt to one of the chosen players, the other chosen player also loses that much life.",
    )
    .damage_amount()],
    ..oracle::SOWER_OF_DISCORD
};
