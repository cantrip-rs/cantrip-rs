use cantrip_api::*;
use cantrip_mechanics::{targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, put a shield counter on another target creature you control" (CR 603.1, 122.1c, 601.2c): the
/// target is another creature (CR 115.1), judged again as the ability resolves (CR 608.2b), and the counter goes on it.
fn shield_another(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(creature, CounterKind::Shield, 1);
    Ok(())
}

/// "You may cast Merfolk spells as though they had flash" (CR 601.3, 601.3b, 702.8a): its controller's, from whatever zone
/// they cast them from, the spell judged as it would be on the stack under them (CR 601.3e); the Merfolk type is read through
/// the words of this card's text (CR 612).
fn merfolk_you_cast(q: &dyn Query, asker: &Asker, spell: ObjectId, caster: PlayerId) -> bool {
    caster == asker.controller && q.chars(spell).has_subtype(q.words(asker.source).subtype(Subtype::Merfolk))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, shield_another, "When this creature enters, put a shield counter on another target creature you control.")
        .targets(&[targets::OTHER_CREATURE_YOU_CONTROL])],
    flash_rules: &[merfolk_you_cast],
    ..oracle::SINGER_OF_SWIFT_RIVERS
};
