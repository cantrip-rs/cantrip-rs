use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::{grant_delayed_ability, have_reach};
use cantrip_mechanics::{fight, targets, triggers};
use cantrip_oracle as oracle;

/// "Equipped creature has reach and ward {2}." (CR 613.1f): one effect in layer 6. The ward is the creature's own ability
/// (CR 702.21a), so "an opponent" is its controller's.
fn have_reach_and_ward(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    have_reach(view, source, chars);
    grant_delayed_ability(view, source, chars);
}

/// "When this Equipment enters, attach it to target creature you control. That creature deals damage equal to its power to up to
/// one target creature you don't control." (CR 701.3, 120.3, 608.2b): each target still legal; with the creature you control
/// illegal nothing is dealt (the 2024-07-05 ruling), as with the other.
fn attach_then_bite(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.attach(item.object, creature);
    g.end_sentence();
    if let Some(victim) = targets::object(g, item, 1) {
        fight::bite(g, creature, victim);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            attach_then_bite,
            "When this Equipment enters, attach it to target creature you control. That creature deals damage equal to its power to up to one target creature you don't control.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_YOU_DONT_CONTROL.optional()]),
        equip(mana("{1}"), "Equip {1}"),
    ],
    delayed: &[triggers::ward::<2>("Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)")],
    statics: &[static_ability(Layer::Ability, attached_object, have_reach_and_ward, "Equipped creature has reach and ward {2}.")],
    ..oracle::HUNTERS_BOW
};
