use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target creature gets +2/+2 and gains horsemanship." No duration is stated, so it lasts until the end of the game (CR 611.2a, 702.31),
/// as the reminder text says; nothing if the target is no longer legal (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    // One sentence about one creature (CR 608.2c): the pump and the keyword are changed together, with no event between.
    instruction(g, |g| {
        g.add_effect(item.object, creature, EffectKind::Pump(2, 2), Duration::Indefinite);
        g.add_effect(item.object, creature, EffectKind::AddKeywords(Keywords::of(&[Keyword::Horsemanship])), Duration::Indefinite);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::RIDING_THE_DILU_HORSE };
