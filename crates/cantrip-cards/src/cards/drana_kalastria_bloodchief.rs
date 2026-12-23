use cantrip_api::*;
use cantrip_mechanics::{pump, targets};
use cantrip_oracle as oracle;

/// "{X}{B}{B}: Target creature gets -0/-X until end of turn and Drana gets +X/+0 until end of turn." X is the amount paid as the
/// ability is activated (CR 107.3a, 602.2b) and is the same for both. One sentence, so both pumps are one instruction (CR 608.2c).
/// With the target illegal the ability does nothing at all, Drana included (CR 608.2b). Drana's pump is on her, so it does nothing
/// if she has left the battlefield (CR 400.7).
fn target_creature_gets_minus_0_x_and_this_gets_plus_x_0(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = item.x as i32;
    g.one_instruction(&mut |g| {
        pump(g, item.object, creature, 0, -x);
        pump(g, item.object, item.object, x, 0);
        Ok(())
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{X}{B}{B}"),
        target_creature_gets_minus_0_x_and_this_gets_plus_x_0,
        "{X}{B}{B}: Target creature gets -0/-X until end of turn and Drana gets +X/+0 until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::DRANA_KALASTRIA_BLOODCHIEF
};
