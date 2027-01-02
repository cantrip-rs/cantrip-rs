use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::has_delayed_ability;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// 1 if the creature Shuriken is about to be unattached from is a Ninja, the word as that Shuriken's text has it (CR 612.2), else 0:
/// asked as the ability is activated, just before its costs are paid (CR 602.2b), and kept as `StackItem::counted`.
fn it_comes_off_a_ninja(q: &dyn Query, asker: &Asker) -> u32 {
    let Asking::Ability(AbilityInstance { acquisition, .. }) = asker.asks else { return 0 };
    q.chars(asker.source).has_subtype(q.words(acquisition.granter).subtype(Subtype::Ninja)) as u32
}

/// "Shuriken deals 2 damage to target creature. That creature's controller gains control of Shuriken unless it was unattached from a
/// Ninja" (CR 201.5a, 611.2a): the Shuriken that gave this instance of the ability is the source of the damage and what changes hands.
/// Whether it came off a Ninja looks back at the unattaching (CR 608.2i), so it was read as the ability was activated.
fn two_damage_then_its_controller_gains_control_of_the_shuriken(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (Some(creature), shuriken) = (targets::object(g, item, 0), item.instance.granter) else { return Ok(()) };
    g.damage(shuriken, Target::Object(creature), 2);
    g.end_sentence();
    if item.counted == 0 {
        let controller = g.controller(creature);
        g.gain_control(item.object, shuriken, controller, Duration::Indefinite);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{2}"), "Equip {2}")],
    // The equipped creature's own ability (CR 613.1f): the {T} is the creature's, and the Shuriken unattached is the one that gave it.
    delayed: &[ability(
        TAP.and(UNATTACH_GIVER),
        two_damage_then_its_controller_gains_control_of_the_shuriken,
        "{T}, Unattach Shuriken: Shuriken deals 2 damage to target creature. That creature's controller gains control of Shuriken unless it was unattached from a Ninja.",
    )
    .targets(&[targets::CREATURE])
    .counted_by(it_comes_off_a_ninja)],
    statics: &[static_ability(
        Layer::Ability,
        attached_object,
        has_delayed_ability::<0>,
        "Equipped creature has \"{T}, Unattach Shuriken: Shuriken deals 2 damage to target creature. That creature's controller gains control of Shuriken unless it was unattached from a Ninja.\"",
    )],
    ..oracle::SHURIKEN
};
