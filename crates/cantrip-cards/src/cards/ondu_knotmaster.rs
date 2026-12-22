use cantrip_api::*;
use cantrip_mechanics::modified::is_modified;
use cantrip_mechanics::triggers::another_creature_you_control_dies;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Whenever another modified creature you control dies" (CR 700.4, 603.10a, 700.9): `another_creature_you_control_dies`, narrowed to a
/// creature that was modified as it last was on the battlefield (a counter on it, an Equipment or an Aura its controller controlled
/// attached), read by the look-back `is_modified` as Costume Closet's trigger does.
fn another_modified_creature_you_control_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    another_creature_you_control_dies(q, me, event)?;
    match event {
        Event::ZoneChange { old, .. } if is_modified(q, *old) => Fired::PLAIN,
        _ => None,
    }
}

/// The Adventure, Throw a Line: "Distribute two +1/+1 counters among one or two target creatures." (CR 601.2d, 122.1): one target
/// gets both, or two targets get one each, as the spell is put on the stack (`distribute_plus_one_counters`).
pub static THROW_A_LINE: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(1, 2)], effects::distribute_plus_one_counters),
    divide: Some(Divide { total: 2, reads: None }),
    ..oracle::THROW_A_LINE
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, another_modified_creature_you_control_dies),
        effects::two_plus_one_counters_on_this,
        "Whenever another modified creature you control dies, put two +1/+1 counters on this creature.",
    )],
    adventure: Some(&THROW_A_LINE),
    ..oracle::ONDU_KNOTMASTER
};

pub static EXTRA: &[&CardDef] = &[&THROW_A_LINE];
