use cantrip_api::*;
use cantrip_mechanics::{effects, select, targets, triggers};
use cantrip_oracle as oracle;

/// The X of the spell the creature was (CR 107.3m), 0 for one that was not cast.
fn x_it_was_cast_with(q: &dyn Query, asker: &Asker) -> u32 {
    q.obj(asker.source).x
}

pub static CARD: CardDef = CardDef {
    // "This creature enters with X +1/+1 counters on it." (CR 614.1c, 107.3m)
    enters: Some(effects::enters_with_x_counters::<{ CounterKind::PlusOne as usize }>),
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::destroy_each_target,
        "When this creature enters, destroy any number of target artifacts and/or enchantments with total mana value X or less.",
    )
    // The total is a rule of the targets together: judged as they are chosen and again as it resolves (CR 601.2c, 608.2b).
    .targets(&[targets::ARTIFACT_OR_ENCHANTMENT.between(0, TargetSpec::ANY_NUMBER).together(select::total_mana_value_at_most(TargetSpec::COUNTED))])
    .counted_by(x_it_was_cast_with)],
    ..oracle::RAMPAGING_YAO_GUAI
};
