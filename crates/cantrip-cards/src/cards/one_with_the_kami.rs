use cantrip_api::*;
use cantrip_mechanics::{modified, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever enchanted creature or another modified creature you control dies" (CR 603.10a, 700.4, 700.9): the creature this Aura
/// enchanted, whoever controlled it and whether or not it was modified, or any other modified creature this ability's controller
/// controlled, each as it last was on the battlefield. Once for each that dies; the ability is about that creature.
fn enchanted_or_another_modified_creature_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::ZoneChange { old, .. } = event else { return None };
    triggers::attached_creature_dies_about_it(q, me.source, event).or_else(|| {
        if !modified::is_modified(q, *old) {
            return None;
        }
        triggers::creature_you_control_dies(q, me, event).and(Fired::about(Target::Object(*old)))
    })
}

/// "Create X 1/1 colorless Spirit creature tokens, where X is that creature's power" (CR 111.1, 608.2h): its power as it last was
/// on the battlefield; none for a power of 0 or less (CR 107.1b).
fn spirits_equal_to_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let power = g.chars(creature).power.unwrap_or(0).max(0) as u32;
    tokens::create(g, item.controller, &tokens::SPIRIT_1_1_COLORLESS, power)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE_YOU_CONTROL),
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, enchanted_or_another_modified_creature_dies),
        spirits_equal_to_its_power,
        "Whenever enchanted creature or another modified creature you control dies, create X 1/1 colorless Spirit creature tokens, where X is that creature's power. (Equipment, Auras you control, and counters are modifications.)",
    )],
    ..oracle::ONE_WITH_THE_KAMI
};

pub static EXTRA: &[&CardDef] = &[&tokens::SPIRIT_1_1_COLORLESS];
