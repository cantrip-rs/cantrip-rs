use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, targets};
use cantrip_oracle as oracle;

/// "When enchanted creature deals combat damage to a player" (CR 510.2, 603.2c): the creature is the subject, "it".
fn enchanted_creature_deals_combat_damage_to_player(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source: dealer, target: Target::Player(_), amount, kind, .. }
            if kind.is_combat() && *amount > 0 && q.attached_to(source) == Some(*dealer) =>
        {
            Fired::about(Target::Object(*dealer))
        }
        _ => None,
    }
}

/// "Sacrifice it and attach this Aura to a creature you control. If you do, untap all creatures you control and after this phase,
/// there is an additional combat phase." (CR 701.21a, 701.3a, 500.8). The creature is chosen, not targeted, once the other is
/// gone, among those this Aura can enchant (CR 303.4j), and with the Aura gone there is nothing to attach; both must happen for
/// the rest to.
fn sacrifice_it_and_move_on(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(enchanted) = item.subject else { return Ok(()) };
    let you = item.controller;
    let sacrificed = !g.sacrifice(you, &[enchanted]).is_empty();
    let on_battlefield = g.is_on_battlefield(item.object);
    let creatures: Vec<ObjectId> =
        g.permanents_of(you).into_iter().filter(|&id| on_battlefield && g.chars(id).is(CardType::Creature) && g.can_attach_to(item.object, id)).collect();
    let chosen = choose::select(g, you, item.object, Purpose::Attach, creatures, select::creature_permanents(select::as_many_as_can(1)))?;
    let attached = chosen.first().is_some_and(|&creature| g.attach(item.object, creature));
    g.end_sentence();
    if sacrificed && attached {
        effects::untap_your_creatures_and_add_a_combat_phase(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE_YOU_CONTROL),
    abilities: &[triggered(
        when(EventMask::DAMAGE, enchanted_creature_deals_combat_damage_to_player),
        sacrifice_it_and_move_on,
        "When enchanted creature deals combat damage to a player, sacrifice it and attach this Aura to a creature you control. If you do, untap all creatures you control and after this phase, there is an additional combat phase.",
    )],
    ..oracle::BREATH_OF_FURY
};
