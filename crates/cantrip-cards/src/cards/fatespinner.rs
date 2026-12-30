use cantrip_api::*;
use cantrip_mechanics::{choose, triggers};
use cantrip_oracle as oracle;

/// What each of the card's words names, in the order they are printed.
const PARTS: [SkippedPart; 3] = [SkippedPart::DrawStep, SkippedPart::MainPhase, SkippedPart::CombatPhase];

/// "That player chooses draw step, main phase, or combat phase. The player skips each instance of the chosen step or phase this turn."
/// (CR 500.11, 614.10): both main phases, and any an effect adds to the turn (CR 500.8).
fn skip_the_chosen_part(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    let chosen = choose::option(g, player, item.object, item.ability.card, 0..3)?;
    g.end_sentence();
    g.skip_every(item, player, PARTS[usize::from(chosen)], Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    labels: &["draw step", "main phase", "combat phase"],
    abilities: &[triggered(
        triggers::EACH_OPPONENTS_UPKEEP,
        skip_the_chosen_part,
        "At the beginning of each opponent's upkeep, that player chooses draw step, main phase, or combat phase. The player skips each instance of the chosen step or phase this turn.",
    )],
    ..oracle::FATESPINNER
};
