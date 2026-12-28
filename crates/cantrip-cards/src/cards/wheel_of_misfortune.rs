use cantrip_api::*;
use cantrip_mechanics::{choose, effects, players};
use cantrip_oracle as oracle;

/// The most a player may choose. The card names no limit (CR 107.1); this one is past any life total play reaches, and small enough
/// that the damage, doubled four times over, is counted exactly (KI-197, beyond practical scale).
const MOST: u32 = 100_000_000;

/// "Each player secretly chooses a number 0 or greater, then all players reveal those numbers simultaneously and determine the
/// highest and lowest numbers revealed this way." (CR 101.4): chosen in turn order, nobody told a number, or anything of one, until
/// the last is in. A player who left the game before then reveals none (CR 104.3a, 102.1), so theirs is neither the highest nor the
/// lowest. "Wheel of Misfortune deals damage equal to the highest number to each player who chose that number", as one event however
/// many they are (the ruling). "Each player who didn't choose the lowest number discards their hand, then draws seven cards": where
/// all chose the same number it is the lowest too, and nobody does.
fn wheel(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let everyone: Vec<PlayerId> = g.state().apnap().collect();
    let mut numbers: Vec<(PlayerId, u32)> = Vec::new();
    players::each_in_secret(g, &everyone, |g, player| {
        numbers.push((player, choose::number(g, player, item.object, 0, MOST, "Secretly choose a number")?));
        Ok(())
    })?;
    numbers.retain(|&(player, _)| g.state().in_game(player));
    let chosen = || numbers.iter().map(|&(_, number)| number);
    let (Some(highest), Some(lowest)) = (chosen().max(), chosen().min()) else { return Ok(()) };
    let hits: Vec<_> = numbers.iter().filter(|&&(_, n)| n == highest).map(|&(player, _)| (item.object, Target::Player(player), highest)).collect();
    g.damage_together(&hits);
    let wheeling: Vec<PlayerId> = numbers.iter().filter(|&&(_, n)| n != lowest).map(|&(player, _)| player).collect();
    effects::players_discard_hands_then_draw_seven(g, &wheeling);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], wheel), ..oracle::WHEEL_OF_MISFORTUNE };
