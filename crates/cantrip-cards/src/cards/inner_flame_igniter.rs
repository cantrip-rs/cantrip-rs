use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Creatures you control get +1/+0 until end of turn. If this is the third time this ability has resolved this turn, creatures you
/// control gain first strike until end of turn" (CR 611.2c, 702.7): the pump, then, when this Igniter's ability has resolved
/// twice before this turn (`history().resolutions`), the first strike. Creatures entering later get neither.
fn pump_and_maybe_first_strike(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::pump_creatures_you_control(g, item, 1, 0);
    g.end_sentence();
    if g.history().resolutions(item) == 2 {
        effects::creatures_you_control_gain(g, item, &[Keyword::FirstStrike]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{R}"),
        pump_and_maybe_first_strike,
        "{2}{R}: Creatures you control get +1/+0 until end of turn. If this is the third time this ability has resolved this turn, creatures you control gain first strike until end of turn.",
    )],
    ..oracle::INNER_FLAME_IGNITER
};
