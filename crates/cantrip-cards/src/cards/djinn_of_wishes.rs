use cantrip_api::*;
use cantrip_mechanics::{effects, play_during_resolution, top_of_library};
use cantrip_oracle as oracle;

const PLAY: Question = Question::new(
    "PlayFromLibrary",
    "play {source} without paying its mana cost?",
    "A land uses your land play this turn. If you don't, it is exiled",
    "Play it",
    "Don't play",
);

/// "Reveal the top card of your library. You may play that card without paying its mana cost. If you don't, exile it" (CR 701.20a,
/// 305.1-3, 608.2g, 118.9): the card stays revealed while the play is asked about. A land is played only on your turn with a land play
/// left; a card that can't be played is exiled.
fn reveal_top_may_play_free_else_exile(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(&top) = top_of_library(g, you, 1).first() else { return Ok(()) };
    g.begin_effect_reveal(you, &[top]);
    let terms = CastTerms { instead: Some(ManaCost::ZERO), caster: Some(you), ..CastTerms::default() };
    let played = play_during_resolution::may_play(g, you, top, terms, true, Purpose::Ask(&PLAY))?;
    g.end_effect_reveal(&[top]);
    if !played {
        g.exile(top);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "This creature enters with three wish counters on it" (CR 614.1c), however it enters.
    enters: Some(effects::enters_with_counters::<{ CounterKind::Wish as usize }, 3>),
    abilities: &[ability(
        cost("{2}{U}{U}").and(remove_counters(CounterKind::Wish, 1)),
        reveal_top_may_play_free_else_exile,
        "{2}{U}{U}, Remove a wish counter from this creature: Reveal the top card of your library. You may play that card without paying its mana cost. If you don't, exile it.",
    )],
    ..oracle::DJINN_OF_WISHES
};
