use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::{mentor, statics};
use cantrip_oracle as oracle;

/// "Whenever equipped creature mentors a creature" (CR 702.134c): a mentor ability whose source is the creature this is attached to has
/// resolved, whether or not the creature had it from this Equipment. The ability is about the creature that was its target.
fn equipped_creature_mentors(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let (mentoring, mentored) = mentor::mentored(q, event)?;
    if q.attached_to(me.source) != Some(mentoring) {
        return None;
    }
    Fired::about(Target::Object(mentored))
}

fn shield_counter_on_that_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(creature) = item.subject {
        g.add_counters(creature, CounterKind::Shield, 1);
    }
    Ok(())
}

const TEXT: &str = "Equipped creature gets +1/+1 and has mentor. (Whenever it attacks, put a +1/+1 counter on target attacking creature with lesser power.)";

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::RESOLVED, equipped_creature_mentors),
            shield_counter_on_that_creature,
            "Whenever equipped creature mentors a creature, put a shield counter on that creature. (If that creature would be dealt damage or destroyed, remove a shield counter from it instead.)",
        ),
        equip(mana("{3}"), "Equip {3}"),
    ],
    delayed: &[mentor::MENTOR],
    statics: &[
        static_ability(Layer::Ability, attached_object, statics::grant_delayed_ability, TEXT),
        static_ability(Layer::PtModify, attached_object, statics::plus_pt::<1, 1>, TEXT).continues(),
    ],
    ..oracle::AEGIS_OF_THE_LEGION
};
