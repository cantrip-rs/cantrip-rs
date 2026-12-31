use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Each player adds {B}{R}{G}" (CR 605.1a, 106.4): a mana ability, its mana added to the pool of each player still in the game.
fn each_player_adds_black_red_green(g: &mut dyn Game, _: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    for player in players {
        for mana in [Mana::B, Mana::R, Mana::G] {
            g.add_mana(player, mana, 1);
        }
    }
    Ok(())
}

/// Vigilance is a core keyword. "A player losing unspent mana causes that player to lose that much life" is the core's
/// (`CardDef::lost_mana_costs_life`).
pub static CARD: CardDef = CardDef {
    lost_mana_costs_life: true,
    abilities: &[mana_ability(
        cost("{1}, {T}"),
        add_each(&[Mana::B, Mana::R, Mana::G]).by(each_player_adds_black_red_green),
        "{1}, {T}: Each player adds {B}{R}{G}.",
    )],
    ..oracle::YURLOK_OF_SCORCH_THRASH
};
