use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "If defending player controls no black nontoken permanents" (CR 603.4, 508.5): asked as this attacks and again as the ability resolves.
/// A token never counts; any other black permanent does, a land included.
fn defending_player_controls_no_black_nontoken_permanents(q: &dyn Query, me: &Asker) -> bool {
    let black = q.words(me.source).color(Color::Black);
    !q.defending_player(me.source).is_some_and(|player| q.permanents_of(player).into_iter().any(|id| !q.obj(id).token && q.chars(id).colors.has(black)))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        effects::this_doesnt_untap_during_your_next_untap_step,
        "Whenever this creature attacks, if defending player controls no black nontoken permanents, it doesn't untap during your next untap step.",
    )
    .condition(defending_player_controls_no_black_nontoken_permanents)],
    ..oracle::SPECTRAL_BEARS
};
