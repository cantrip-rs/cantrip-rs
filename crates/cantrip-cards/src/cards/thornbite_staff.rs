use cantrip_api::*;
use cantrip_mechanics::attach::{self, attached_object, equip};
use cantrip_mechanics::statics::has_delayed_ability;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a Shaman creature enters" (CR 603.6a): anyone's, under any controller (the 2008-04-01 ruling), the type read
/// through the words of the Equipment's text (CR 612.2). The entering creature is the trigger's subject.
fn a_shaman_creature_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. } if to.is(ZoneKind::Battlefield) => {
            let chars = q.chars(*new);
            if chars.is(CardType::Creature) && chars.has_subtype(q.words(me.source).subtype(Subtype::Shaman)) {
                Fired::about(Target::Object(*new))
            } else {
                None
            }
        }
        _ => None,
    }
}

/// "You may attach this Equipment to it" (CR 701.3a).
fn may_attach_to_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    attach::may_attach_to(g, item.controller, item.object, creature, Purpose::Attach)
}

/// "Equipped creature has [two abilities]" (CR 613.1f): both are the creature's own, so their "you" and "this creature" are
/// its controller and itself (CR 113.8, the 2008-04-01 ruling).
fn have_the_damage_and_untap_abilities(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    has_delayed_ability::<0>(view, source, chars);
    has_delayed_ability::<1>(view, source, chars);
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(when_asked(EventMask::ZONE_CHANGE, a_shaman_creature_enters), may_attach_to_it, "Whenever a Shaman creature enters, you may attach this Equipment to it."),
        equip(mana("{4}"), "Equip {4}"),
    ],
    delayed: &[
        ability(cost("{2}").and(TAP), effects::damage_first_target::<1>, "{2}, {T}: This creature deals 1 damage to any target.").targets(&[targets::ANY]),
        triggered(triggers::CREATURE_DIES, effects::untap_self, "Whenever a creature dies, untap this creature."),
    ],
    statics: &[static_ability(
        Layer::Ability,
        attached_object,
        have_the_damage_and_untap_abilities,
        "Equipped creature has \"{2}, {T}: This creature deals 1 damage to any target\" and \"Whenever a creature dies, untap this creature.\"",
    )],
    ..oracle::THORNBITE_STAFF
};
