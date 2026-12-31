use cantrip_api::*;
use cantrip_mechanics::statics::grant_delayed_ability;
use cantrip_mechanics::{attach, targets, tokens};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks" of the ability Animal Friend gave the creature (CR 508.1, 603.2): the creature with it, declared as
/// an attacker. As Spare Dagger's, the trigger's subject is the giver (Animal Friend), so its effect can leave the giver out of its count.
fn this_creature_attacks(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let Event::Attacks { attacker, .. } = event else { return None };
    if *attacker != asker.source {
        return None;
    }
    Fired::about(Target::Object(q.ability_giver(asker)?))
}

/// "Create a 1/1 green Squirrel creature token. Put a +1/+1 counter on that token for each Aura and Equipment attached to this creature
/// other than Animal Friend." (CR 111.1, 122.1): counted as the trigger resolves, or as the creature last was on the battlefield if it has
/// left (CR 608.2h). Only the Animal Friend that gave the ability, the trigger's subject, is left out.
fn create_squirrel_with_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut attached = attach::auras_and_equipment_last_attached_to(g, item.object);
    attached.retain(|&id| Some(id) != item.subject.object());
    tokens::create_with_counters(g, item.controller, &tokens::SQUIRREL, attached.len() as i32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    delayed: &[triggered(
        when_asked(EventMask::ATTACKS, this_creature_attacks),
        create_squirrel_with_counters,
        "Whenever this creature attacks, create a 1/1 green Squirrel creature token. Put a +1/+1 counter on that token for each Aura and Equipment attached to this creature other than Animal Friend.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        attach::attached_object,
        grant_delayed_ability,
        "Enchanted creature has \"Whenever this creature attacks, create a 1/1 green Squirrel creature token. Put a +1/+1 counter on that token for each Aura and Equipment attached to this creature other than Animal Friend.\"",
    )],
    ..oracle::ANIMAL_FRIEND
};

pub static EXTRA: &[&CardDef] = &[&tokens::SQUIRREL];
