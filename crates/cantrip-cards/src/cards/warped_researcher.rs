use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever a player cycles a card" (CR 702.29a, 603.2): any player's cycling, the discard of a card to pay a cycling cost. The
/// `Event::Cycled` names the card and its cycler, and either player's cycling matches, so this is no "you" matcher.
fn a_player_cycles(_: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    if matches!(event, Event::Cycled { .. }) { Fired::PLAIN } else { None }
}

/// "this creature gains flying and shroud until end of turn" (CR 611.2a, 613.1f): the two grants are one sentence, so they are one
/// instruction with two changes to this creature (`Game::one_instruction`).
fn this_gains_flying_and_shroud(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.one_instruction(&mut |g| {
        effects::this_gains_flying(g, item)?;
        effects::this_gains_shroud(g, item)
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::CYCLED, a_player_cycles),
        this_gains_flying_and_shroud,
        "Whenever a player cycles a card, this creature gains flying and shroud until end of turn.",
    )],
    ..oracle::WARPED_RESEARCHER
};
