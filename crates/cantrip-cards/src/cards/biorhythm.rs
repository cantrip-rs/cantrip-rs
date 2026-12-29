use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Each player's life total becomes the number of creatures they control." (CR 119.5): every count is taken as it resolves, and
/// each player gains or loses the difference, all in one event, so a player who can't gain life keeps a total below the count
/// (CR 119.7). A player with no creature goes to 0 and loses as a state-based action (CR 704.5a).
fn each_life_total_becomes_their_creature_count(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let changes: Vec<Together> = players
        .into_iter()
        .map(|player| {
            let creatures = g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).count() as i32;
            Together::Life { player, amount: creatures - g.state().player(player).life }
        })
        .collect();
    g.together(&changes);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], each_life_total_becomes_their_creature_count), ..oracle::BIORHYTHM };
