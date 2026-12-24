use cantrip_api::*;
use cantrip_mechanics::{each_of_players_sacrifices, triggers};
use cantrip_oracle as oracle;

/// "Each player who controls the most lands sacrifices two lands of their choice" (CR 701.21a, 101.4): the players tied for the
/// most lands, judged as the ability resolves, each sacrifice two lands together, chosen in turn order. Nobody controlling a
/// land (so everybody tied at none) sacrifices nothing.
fn each_player_who_controls_the_most_lands_sacrifices_two_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let counts: Vec<(PlayerId, usize)> = g
        .state()
        .apnap()
        .map(|p| (p, g.permanents_of(p).into_iter().filter(|&id| g.chars(id).is(CardType::Land)).count()))
        .collect();
    let most = counts.iter().map(|&(_, n)| n).max();
    let players: Vec<PlayerId> = counts.into_iter().filter(|&(_, n)| Some(n) == most).map(|(p, _)| p).collect();
    each_of_players_sacrifices(g, &players, item.object, 2, |q, id| q.chars(id).is(CardType::Land))?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        each_player_who_controls_the_most_lands_sacrifices_two_lands,
        "Whenever this creature attacks, each player who controls the most lands sacrifices two lands of their choice.",
    )],
    ..oracle::TECTONIC_HELLION
};
