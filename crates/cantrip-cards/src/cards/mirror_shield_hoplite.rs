use cantrip_api::*;
use cantrip_mechanics::copy;
use cantrip_oracle as oracle;

/// "Whenever a creature you control becomes the target of a backup ability" (CR 115.1, 702.165a, 603.2c): a creature on the
/// battlefield under this ability's controller, targeted by an ability on the stack that is backup, whoever controls it. About that
/// ability there, to copy it.
fn creature_you_control_becomes_the_target_of_a_backup_ability(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::BecameTarget { target: Target::Object(creature), ability: true, serial, .. } = *event else { return None };
    let yours = q.is_on_battlefield(creature) && q.controller(creature) == me.controller && q.chars(creature).is(CardType::Creature);
    let targeting = q.state().stack.iter().find(|i| i.serial == serial && i.kind == StackKind::Triggered)?;
    let backup = q.triggered_ability(targeting.ability).is_some_and(|def| def.keyword_family == Some(KeywordFamily::Backup));
    (yours && backup).then_some(Target::Ability(serial)).and_then(Fired::about)
}

/// Vigilance is a core keyword read from its characteristics. The copy is of an ability of the creature with backup, so "another
/// creature" and the abilities gained are that creature's (CR 707.10, the ruling).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BECAME_TARGET, creature_you_control_becomes_the_target_of_a_backup_ability),
        copy::copy_the_activated_ability,
        "Whenever a creature you control becomes the target of a backup ability, copy that ability. You may choose new targets for the copy. This ability triggers only once each turn.",
    )
    .triggers_each_turn(1)],
    ..oracle::MIRROR_SHIELD_HOPLITE
};
