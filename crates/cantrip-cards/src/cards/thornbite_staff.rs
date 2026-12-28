use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, may_attach_to_it};
use cantrip_mechanics::statics::has_delayed_ability;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "Equipped creature has [two abilities]" (CR 613.1f): both are the creature's own, so their "you" and "this creature" are
/// its controller and itself (CR 113.8, the 2008-04-01 ruling).
fn have_the_damage_and_untap_abilities(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    has_delayed_ability::<0>(view, source, chars);
    has_delayed_ability::<1>(view, source, chars);
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(when_asked(EventMask::ZONE_CHANGE, triggers::creature_of_subtype_enters::<{ lands::sub(Subtype::Shaman) }>), may_attach_to_it, "Whenever a Shaman creature enters, you may attach this Equipment to it."),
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
