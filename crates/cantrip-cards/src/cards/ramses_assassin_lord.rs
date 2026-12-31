use cantrip_api::*;
use cantrip_api::history::Attacked;
use cantrip_mechanics::{effects, lands, statics};
use cantrip_oracle as oracle;

/// "Whenever a player loses the game, if they were attacked this turn by an Assassin you controlled" (CR 603.4, 508.1): a
/// creature of yours that was an Assassin as it was declared as an attacker of that player, whatever has become of it since;
/// not of their planeswalker or battle, nor put onto the battlefield attacking. Declaring is the active player's, so the
/// attacker was yours in your turn (CR 508.1a). The facts are past, so the intervening "if" can't change before it resolves.
/// A loss looks back (CR 603.10f), so this triggers even as Ramses leaves at the same time.
fn a_player_your_assassins_attacked_loses(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::GameLost { player, .. } = *event else { return None };
    let assassin = q.words(me.source).subtype(Subtype::Assassin);
    q.history()
        .this_turn()
        .iter()
        .any(|r| match r.event {
            Event::Attacks { attacker, known, defender: Target::Player(p), .. } => {
                p == player && r.active == me.controller && Attacked { attacker, known }.chars(q).has_subtype(assassin)
            }
            _ => false,
        })
        .then_some(())
        .and(Fired::PLAIN)
}

/// Deathtouch is a core keyword read from its characteristics.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::other_of_subtype_you_control::<{ lands::sub(Subtype::Assassin) }>,
        statics::plus_pt::<1, 1>,
        "Other Assassins you control get +1/+1.",
    )],
    abilities: &[triggered(
        when_asked(EventMask::GAME_OVER, a_player_your_assassins_attacked_loses),
        effects::you_win_the_game,
        "Whenever a player loses the game, if they were attacked this turn by an Assassin you controlled, you win the game.",
    )],
    ..oracle::RAMSES_ASSASSIN_LORD
};
