use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Each player who controls a permanent named Bonder's Ornament draws a card." (CR 201.2a, 121.2): who does is judged as the
/// ability resolves, each player once however many they control (the ruling), and they draw in turn order from the active
/// player (CR 101.4).
fn each_player_with_an_ornament_draws(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g
        .state()
        .apnap()
        .filter(|&player| g.permanents_of(player).into_iter().any(|id| g.chars(id).is_named("Bonder's Ornament")))
        .collect();
    for player in players {
        g.draw(player, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        ability(
            cost("{4}").and(TAP),
            each_player_with_an_ornament_draws,
            "{4}, {T}: Each player who controls a permanent named Bonder's Ornament draws a card.",
        ),
    ],
    ..oracle::BONDERS_ORNAMENT
};
