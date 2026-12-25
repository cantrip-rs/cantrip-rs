use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Tap all other artifacts. They don't untap during their controllers' untap steps for as long as this artifact remains tapped."
/// (CR 701.26a, 502.3, 611.2b): every other artifact on the battlefield, whoever controls it, is tapped together, and each stays
/// held through its controller's untap steps for as long as the source remains tapped.
fn tap_all_other_artifacts_held_while_this_remains_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let artifacts: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| id != item.object && g.chars(id).is(CardType::Artifact))
        .collect();
    g.tap_together(&artifacts);
    instruction(g, |g| {
        for &artifact in &artifacts {
            g.add_effect(item.object, artifact, EffectKind::DoesntUntap, Duration::WhileSourceTapped);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{2}").and(TAP),
            tap_all_other_artifacts_held_while_this_remains_tapped,
            "{2}, {T}: Tap all other artifacts. They don't untap during their controllers' untap steps for as long as this artifact remains tapped.",
        ),
    ],
    ..oracle::KILL_SWITCH
};
