use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Whenever enchanted creature deals damage to a creature" (CR 603.2, 120.3), about "the other creature", the one dealt damage. The
/// enchanted creature dealing damage to itself triggers it too, and then there is no other creature.
fn enchanted_creature_deals_damage_to_a_creature(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    if let Event::Damage { source, target: Target::Object(id), .. } = event
        && q.attached_to(asker.source) == Some(*source)
        && q.chars(*id).is(CardType::Creature)
    {
        return if id == source { Fired::PLAIN } else { Fired::about(Target::Object(*id)) };
    }
    None
}

/// "Gain control of the other creature for as long as this Aura remains on the battlefield" (CR 611.2b, 613.1b): the creature the
/// enchanted creature dealt damage to, read from the trigger's subject. Nothing if that creature is no longer on the battlefield.
fn gain_control_of_the_creature_it_damaged_while_on_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    g.gain_control(item.object, creature, item.controller, Duration::WhileSourceOnBattlefield);
    Ok(())
}

/// Charisma: "Enchant creature / Whenever enchanted creature deals damage to a creature, gain control of the other creature for as
/// long as this Aura remains on the battlefield."
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, enchanted_creature_deals_damage_to_a_creature),
        gain_control_of_the_creature_it_damaged_while_on_battlefield,
        "Whenever enchanted creature deals damage to a creature, gain control of the other creature for as long as this Aura remains on the battlefield.",
    )],
    enchant: Some(targets::CREATURE),
    ..oracle::CHARISMA
};
