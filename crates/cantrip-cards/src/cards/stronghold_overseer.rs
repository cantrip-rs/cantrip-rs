use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Creatures with shadow get +1/+0 until end of turn and creatures without shadow get -1/-0 until end of turn" (CR 611.2c): the
/// creatures on the battlefield as this resolves, the ones with shadow judged then (CR 702.28b). Both halves are one instruction.
fn shadow_plus_one_others_minus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    instruction(g, |g| {
        effects::pump_creatures_where(g, item.object, |q, id| q.chars(id).keywords.has(Keyword::Shadow), 1, 0);
        effects::pump_creatures_where(g, item.object, |q, id| !q.chars(id).keywords.has(Keyword::Shadow), -1, 0);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{B}{B}"),
        shadow_plus_one_others_minus_one,
        "{B}{B}: Creatures with shadow get +1/+0 until end of turn and creatures without shadow get -1/-0 until end of turn.",
    )],
    ..oracle::STRONGHOLD_OVERSEER
};
