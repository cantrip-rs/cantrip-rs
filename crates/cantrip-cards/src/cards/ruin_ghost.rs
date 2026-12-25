use cantrip_api::*;
use cantrip_mechanics::{exile_and_return_under, targets};
use cantrip_oracle as oracle;

/// "Exile target land you control, then return it to the battlefield under your control" (CR 110.2a): under the ability's controller,
/// whoever owns the land. Nothing if it is no longer a legal target (CR 608.2b).
fn blink_under_your_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = targets::object(g, item, 0) else { return Ok(()) };
    exile_and_return_under(g, land, item.controller)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{W}").and(TAP),
        blink_under_your_control,
        "{W}, {T}: Exile target land you control, then return it to the battlefield under your control.",
    )
    .targets(&[targets::LAND_YOU_CONTROL])],
    ..oracle::RUIN_GHOST
};
