use cantrip_api::*;
use cantrip_mechanics::{statics, triggers};
use cantrip_oracle as oracle;

/// "That player simultaneously untaps each tapped artifact, creature, and land they control and taps each untapped artifact, creature, and
/// land they control" (CR 701.26, 608.2c): which are tapped is seen once, before any changes, and all change in one instruction.
fn that_player_untaps_the_tapped_and_taps_the_untapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let mut permanents = g.permanents_of(player);
    permanents.retain(|&id| [CardType::Artifact, CardType::Creature, CardType::Land].iter().any(|&kind| g.chars(id).is(kind)));
    let (tapped, untapped): (Vec<ObjectId>, Vec<ObjectId>) = permanents.into_iter().partition(|&id| g.obj(id).tapped);
    instruction(g, |g| {
        g.untap_together(&tapped);
        g.tap_together_by(player, &untapped);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    skip_steps: &[SkipStep { applies: statics::each_player_skips_the_step, step: Step::Untap }],
    abilities: &[triggered(
        triggers::EACH_PLAYERS_UPKEEP,
        that_player_untaps_the_tapped_and_taps_the_untapped,
        "At the beginning of each player's upkeep, that player simultaneously untaps each tapped artifact, creature, and land they control and taps each untapped artifact, creature, and land they control.",
    )],
    ..oracle::SANDS_OF_TIME
};
