use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a Royal Role token attached to that creature." (CR 111.10j-r, 303.7): the nontoken creature that entered, the trigger's
/// subject, is not targeted; no Role is made if it has left (CR 303.4i, 608.2b).
fn create_a_royal_role_attached_to_that_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(creature) = item.subject {
        tokens::create_role(g, &tokens::ROYAL_ROLE, item.controller, creature)?;
    }
    Ok(())
}

/// "Create a Sorcerer Role token attached to that creature." (CR 111.10j-r, 303.7): the entering creature, as above.
fn create_a_sorcerer_role_attached_to_that_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(creature) = item.subject {
        tokens::create_role(g, &tokens::SORCERER_ROLE, item.controller, creature)?;
    }
    Ok(())
}

/// "Create a Monster Role token attached to that creature." (CR 111.10j-r, 303.7): the entering creature, as above.
fn create_a_monster_role_attached_to_that_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(creature) = item.subject {
        tokens::create_role(g, &tokens::MONSTER_ROLE, item.controller, creature)?;
    }
    Ok(())
}

/// "Whenever Gylwain or another nontoken creature you control enters" (CR 603.6a): Gylwain itself, a token copy too, since "nontoken"
/// qualifies only "another creature". The trigger is about the permanent that entered.
fn this_or_another_nontoken_creature_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. } if to.is(ZoneKind::Battlefield) && *new == me.source => Fired::about(Target::Object(*new)),
        _ => triggers::another_nontoken_you_control_enters::<{ triggers::CREATURE_TYPE }>(q, me, event),
    }
}

static MODAL: ModalDef = modes(&[
    mode(create_a_royal_role_attached_to_that_creature, "Create a Royal Role token attached to that creature."),
    mode(create_a_sorcerer_role_attached_to_that_creature, "Create a Sorcerer Role token attached to that creature."),
    mode(create_a_monster_role_attached_to_that_creature, "Create a Monster Role token attached to that creature."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        when_asked(EventMask::ZONE_CHANGE, this_or_another_nontoken_creature_you_control_enters),
        &MODAL,
        "Whenever Gylwain or another nontoken creature you control enters, choose one \u{2014}\n\u{2022} Create a Royal Role token attached to that creature.\n\u{2022} Create a Sorcerer Role token attached to that creature.\n\u{2022} Create a Monster Role token attached to that creature.",
    )],
    ..oracle::GYLWAIN_CASTING_DIRECTOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::ROYAL_ROLE, &tokens::SORCERER_ROLE, &tokens::MONSTER_ROLE];
