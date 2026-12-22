use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// The legal target gains first strike until end of turn (CR 608.2b, 702.7b).
fn first_strike(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    effects::gain_until_end_of_turn(g, item.object, target, Keyword::FirstStrike);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
        cost("{R}").and(TAP),
        first_strike,
        "{R}, {T}: Target creature gains first strike until end of turn.",
    ).targets(&[targets::CREATURE]),
        ability(cost("{W}").and(TAP), effects::tap_targets, "{W}, {T}: Tap target creature.").targets(&[targets::CREATURE]),
    ],
    ..oracle::THORNSCAPE_APPRENTICE
};
