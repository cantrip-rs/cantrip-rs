use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "That creature loses first strike until end of turn" (CR 611.2a, 613.1f): the other creature in the block, the subject, if it is
/// still on the battlefield as this resolves (CR 400.7). First strike it gains later is not lost (CR 613.7).
fn that_creature_loses_first_strike(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(other) = item.subject.object() else { return Ok(()) };
    if g.is_on_battlefield(other) {
        g.add_effect(item.object, other, EffectKind::LoseKeywords(Keywords::of(&[Keyword::FirstStrike])), Duration::EndOfTurn);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BLOCKS, triggers::blocks_or_becomes_blocked),
        that_creature_loses_first_strike,
        "Whenever this creature blocks or becomes blocked by a creature, that creature loses first strike until end of turn.",
    )],
    ..oracle::TALRUUM_CHAMPION
};
