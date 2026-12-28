use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Whenever another creature you control dies" (CR 700.4, 603.10a), about that creature, which "that creature" reads as it
/// last was on the battlefield.
fn another_creature_you_control_dies_about_it(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::ZoneChange { old, .. } = event else { return None };
    triggers::another_creature_you_control_dies(q, me, event)?;
    Fired::about(Target::Object(*old))
}

/// "Put a +1/+1 counter on Uglúk. If that creature was a Goblin or Orc, put two +1/+1 counters on Uglúk instead." (CR 608.2h,
/// 612, 122.1): one instruction, its number read of the creature as it last existed.
fn grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(died) = item.subject else { return Ok(()) };
    let words = g.words(item.object);
    let chars = g.chars(died);
    let count = if chars.has_subtype(words.subtype(Subtype::Goblin)) || chars.has_subtype(words.subtype(Subtype::Orc)) { 2 } else { 1 };
    g.add_counters(item.object, CounterKind::PlusOne, count);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, another_creature_you_control_dies_about_it),
        grow,
        "Whenever another creature you control dies, put a +1/+1 counter on Uglúk. If that creature was a Goblin or Orc, put two +1/+1 counters on Uglúk instead.",
    )],
    ..oracle::UGL_K_OF_THE_WHITE_HAND
};
