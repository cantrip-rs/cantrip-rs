use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_mechanics::trample_until_end_of_turn;
use cantrip_oracle as oracle;

/// "Target creature gains trample until end of turn." (CR 608.2b, 611.2a).
fn grant_trample(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    trample_until_end_of_turn(g, item.object, creature);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{G}").and(TAP), grant_trample,
        "{G}, {T}: Target creature gains trample until end of turn.")
        .targets(&[targets::CREATURE]),
        ability(
        cost("{U}").and(TAP),
        effects::first_target_gains_flying,
        "{U}, {T}: Target creature gains flying until end of turn.",
    )
    .targets(&[targets::CREATURE]),
    ],
    ..oracle::BANT_BATTLEMAGE
};
