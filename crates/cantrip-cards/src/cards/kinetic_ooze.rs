use cantrip_api::*;
use cantrip_mechanics::{destroy_target, double, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target artifact or enchantment with mana value X or less" (CR 115.1, 202.3): X is the X of the spell that became this
/// permanent, 0 if it wasn't cast (CR 107.3m); a permanent's own {X} counts 0 in its mana value (the ruling).
fn artifact_or_enchantment_within_x(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::ARTIFACT_OR_ENCHANTMENT.filter)(q, asker, t)
        && matches!(t, Target::Object(id) if q.mana_value(id) <= u32::from(q.obj(asker.source).x))
}

/// "Destroy up to one target artifact or enchantment with mana value X or less. If X is 5 or more, you draw a card. If X is 10
/// or more, double the number of +1/+1 counters on any number of other target creatures." (CR 701.8a, 121.1, 701.10e, 608.2b-c):
/// the three sentences in turn, X read from this permanent, as it last was if it is gone.
fn destroy_draw_double(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = u32::from(g.obj(item.object).x);
    for slot in g.state().spec_targets(item, 0) {
        destroy_target(g, item, slot);
    }
    g.end_sentence();
    if x >= 5 {
        effects::draw(g, item, 1)?;
    }
    g.end_sentence();
    if x >= 10 {
        let creatures: Vec<ObjectId> = g.state().spec_targets(item, 1).filter_map(|slot| targets::object(g, item, slot)).collect();
        double::counters(g, &creatures, CounterKind::PlusOne);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_x_counters::<{ CounterKind::PlusOne as usize }>),
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        destroy_draw_double,
        "When this creature enters, destroy up to one target artifact or enchantment with mana value X or less. If X is 5 or more, you draw a card. If X is 10 or more, double the number of +1/+1 counters on any number of other target creatures.",
    )
    .targets(&[
        target(artifact_or_enchantment_within_x).between(0, 1),
        TargetSpec { min: 0, max: TargetSpec::ANY_NUMBER, ..targets::OTHER_CREATURE },
    ])],
    ..oracle::KINETIC_OOZE
};
