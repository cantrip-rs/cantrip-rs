use cantrip_api::*;
use cantrip_mechanics::your_turn;
use cantrip_oracle as oracle;

/// Combat damage to opponents during your turn (`when_dealt_damage`); `.once_per_batch()` makes the hits of one batch, to
/// one opponent or several, one trigger: "one or more of your opponents" (CR 603.2c).
fn combat_damage_to_an_opponent_during_your_turn(q: &dyn Query, me: &Asker, dealt: &DamageDealt) -> bool {
    dealt.combat && your_turn(q, me) && matches!(dealt.target, Target::Player(p) if q.state().opponents(me.controller).any(|o| o == p))
}

/// "Draw two cards. If your library has no cards in it, you win the game. Fblthp's owner shuffles him into their library."
/// The win is checked as the ability resolves, before the state-based actions could make an empty-library draw lose
/// (CR 704.5b); if the game is over the ability stops there. Otherwise Fblthp is shuffled into his owner's library: the
/// move needs the original object (CR 400.7), but the library is shuffled either way (CR 701.24c).
fn draw_win_and_shuffle(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    g.draw(you, 2);
    if g.state().zone(Zone::library(you)).is_empty() {
        g.win_game(you);
        if g.state().is_over() {
            return Ok(());
        }
    }
    g.put_into_library(&[item.object], LibraryPlace::ShuffledIn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_dealt_damage(combat_damage_to_an_opponent_during_your_turn),
        draw_win_and_shuffle,
        "When one or more of your opponents are dealt combat damage during your turn, draw two cards. If your library has no cards in it, you win the game. Fblthp's owner shuffles him into their library. (If you draw from an empty library this way, you still win the game.)",
    )
    .once_per_batch()],
    ..oracle::FBLTHP_IMPOSSIBLY_LOST
};
