use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "This creature's base power and toughness become equal to that creature's power and toughness until end of turn" (CR 611.2a,
/// 613.4b): the other creature in the block, the subject, has its power and toughness read once as this resolves, as they last
/// were if it has left the battlefield (CR 608.2h). They are set in layer 7b, so counters and pumps on this one count on top.
fn base_power_and_toughness_of_that_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(other) = item.subject.object() else { return Ok(()) };
    let (Some(power), Some(toughness)) = (g.chars(other).power, g.chars(other).toughness) else { return Ok(()) };
    g.add_effect(item.object, item.object, EffectKind::SetPt(power, toughness), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BLOCKS, triggers::blocks_or_becomes_blocked),
        base_power_and_toughness_of_that_creature,
        "Whenever this creature blocks or becomes blocked by a creature, this creature's base power and toughness become equal to that creature's power and toughness until end of turn.",
    )],
    ..oracle::SHAPE_STEALER
};
