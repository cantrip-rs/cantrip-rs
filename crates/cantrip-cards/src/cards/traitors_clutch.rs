use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +1/+0, becomes black, and gains shadow until end of turn." (CR 611.2a, 105.3, 702.28a.) One instruction:
/// black replaces the colors the creature had.
fn traitors_clutch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let black = g.words(item.object).colors(ColorSet::of(Color::Black));
    instruction(g, |g| {
        cantrip_mechanics::pump(g, item.object, creature, 1, 0);
        g.add_effect(item.object, creature, EffectKind::SetColors(black), Duration::EndOfTurn);
        effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Shadow);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], traitors_clutch),
    ways: &[flashback::way(cost("{1}{B}"), "Flashback {1}{B}")],
    ..oracle::TRAITORS_CLUTCH
};
