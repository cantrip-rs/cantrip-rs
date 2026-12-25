use cantrip_api::*;
use cantrip_mechanics::{cumulative_upkeep, cumulative_upkeep::Payment, sacrifice_one_of, triggers};
use cantrip_oracle as oracle;

/// "That player sacrifices a green or white permanent of their choice" (CR 701.21a), the colors read through this enchantment's text
/// (CR 612.2).
fn that_player_sacrifices_a_green_or_white_permanent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    let words = g.words(item.object);
    let (green, white) = (words.color(Color::Green), words.color(Color::White));
    let eligible = g.permanents_of(player).into_iter().filter(|&id| g.chars(id).colors.has(green) || g.chars(id).colors.has(white)).collect();
    sacrifice_one_of(g, player, item.object, 1, eligible)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        cumulative_upkeep!(
            Payment::Life(1),
            "Cumulative upkeep—Pay 1 life. (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)"
        ),
        triggered(triggers::EACH_PLAYERS_UPKEEP, that_player_sacrifices_a_green_or_white_permanent, "At the beginning of each player's upkeep, that player sacrifices a green or white permanent of their choice."),
    ],
    ..oracle::DYSTOPIA
};
