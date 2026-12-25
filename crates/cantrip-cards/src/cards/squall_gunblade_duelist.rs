use cantrip_api::*;
use cantrip_mechanics::{choose, fight::damage_equal_to_power};
use cantrip_oracle as oracle;

/// "As Squall enters, choose a number" (CR 107.1b, 614.12a): zero or any positive number.
fn choose_a_number(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    choose::number_as_enters(g, entering, 0, u32::MAX, "Choose a number")
}

/// "If any of those creatures have power or toughness equal to the chosen number" (CR 607.2d): each as it is now, or as it last was on
/// the battlefield if it has left (CR 608.2h, the ruling).
fn any_matches_the_chosen_number(q: &dyn Query, asker: &Asker, mut creatures: impl Iterator<Item = ObjectId>) -> bool {
    let Some(number) = choose::chosen_number(q, asker).and_then(|n| i32::try_from(n).ok()) else { return false };
    creatures.any(|id| {
        let chars = q.chars(id);
        [chars.power, chars.toughness].contains(&Some(number))
    })
}

/// "Whenever one or more creatures attack one of your opponents, if any of those creatures ..." (CR 603.2c, 603.4): every creature that
/// attacks the player is one of "those creatures", and the condition is about all of them together.
fn creatures_attack_an_opponent_one_matching(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Attacks { attacker, defender: defender @ Target::Player(p), .. } = event else { return None };
    if !q.state().opponents(me.controller).any(|o| o == *p) {
        return None;
    }
    let attackers = q.state().attackers.iter().filter(|a| a.target == *defender).map(|a| a.id);
    any_matches_the_chosen_number(q, me, attackers).then_some(Fired { subject: Target::Object(*attacker), data: [0, u32::from(p.0)] })
}

/// "Squall deals damage equal to its power to defending player": the condition is asked again of the same creatures as this resolves
/// (CR 603.4), and the defending player is the one they attacked, whatever Squall itself is doing.
fn damage_the_defending_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let asker = g.item_asker(item, item.controller);
    let those = g.event_objects(item).to_vec();
    if any_matches_the_chosen_number(g, &asker, those.into_iter()) {
        let power = damage_equal_to_power(g, item.object);
        g.damage(item.object, Target::Player(PlayerId(item.data[1] as u8)), power);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(choose_a_number),
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, creatures_attack_an_opponent_one_matching),
        damage_the_defending_player,
        "Whenever one or more creatures attack one of your opponents, if any of those creatures have power or toughness equal to the chosen number, Squall deals damage equal to its power to defending player.",
    )
    .once_per_batch()
    .batch_by_data()],
    ..oracle::SQUALL_GUNBLADE_DUELIST
};
