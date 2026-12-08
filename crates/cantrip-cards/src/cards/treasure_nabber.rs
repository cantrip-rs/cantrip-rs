use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Whenever an opponent taps an artifact for mana" (CR 603.2, 605.1a, 106.12): an artifact, as it is once tapped (a Treasure
/// that is also a creature or an animated artifact counts through the layers), tapped for mana by a player still in the game
/// who is an opponent of the ability's controller. About the artifact.
fn an_opponent_taps_an_artifact_for_mana(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match *event {
        Event::TappedForMana { permanent, player, .. }
            if q.chars(permanent).is(CardType::Artifact) && q.state().opponents(q.controller(source)).any(|o| o == player) =>
        {
            Fired::about(Target::Object(permanent))
        }
        _ => None,
    }
}

/// "Gain control of that artifact until the end of your next turn." (CR 611.2a, 613.1b): the artifact that was tapped, which
/// stays tapped. An artifact that has left the battlefield is a new object the ability does not reach (CR 400.7).
fn gain_control_of_that_artifact_until_the_end_of_your_next_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(artifact) = item.subject.object() else { return Ok(()) };
    g.gain_control(item.object, artifact, item.controller, Duration::EndOfNextTurnOf(item.controller));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::TAPPED_FOR_MANA, an_opponent_taps_an_artifact_for_mana),
        gain_control_of_that_artifact_until_the_end_of_your_next_turn,
        "Whenever an opponent taps an artifact for mana, gain control of that artifact until the end of your next turn.",
    )],
    ..oracle::TREASURE_NABBER
};
