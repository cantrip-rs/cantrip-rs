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
        cost("{W}").and(TAP),
        first_strike,
        "{W}, {T}: Target creature gains first strike until end of turn.",
    ).targets(&[targets::CREATURE]),
        ability(
        cost("{B}").and(TAP),
        effects::target_creature_gets::<1, 0>,
        "{B}, {T}: Target creature gets +1/+0 until end of turn.",
    ).targets(&[targets::CREATURE]),
    ],
    ..oracle::SHAPER_GUILDMAGE
};
