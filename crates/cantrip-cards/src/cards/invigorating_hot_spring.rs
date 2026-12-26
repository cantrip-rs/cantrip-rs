use cantrip_api::*;
use cantrip_mechanics::modified::is_modified_in_layers;
use cantrip_mechanics::statics::have_haste;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Modified creatures you control have haste." (CR 700.9, 604.1, 613.1f): a creature its controller controls, judged as the
/// layers stand, while it is modified (a counter, an Equipment or an Aura its controller controls is on it). Re-asked on every
/// pass, so the haste comes and goes with the last modification.
fn modified_creatures_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.is(CardType::Creature) && q.controller(affected) == q.controller(source) && is_modified_in_layers(q, affected)
}

pub static CARD: CardDef = CardDef {
    // "This enchantment enters with four +1/+1 counters on it." (CR 614.1c, 122.6)
    enters: Some(effects::enters_with_plus_one_counters::<4>),
    statics: &[static_ability(
        Layer::Ability,
        modified_creatures_you_control,
        have_haste,
        "Modified creatures you control have haste. (Equipment, Auras you control, and counters are modifications.)",
    )],
    // "Remove a +1/+1 counter from this enchantment: Put a +1/+1 counter on target creature you control. Activate only as a
    // sorcery and only once each turn." (CR 602.2, 122.1)
    abilities: &[ability(
        remove_counters(CounterKind::PlusOne, 1),
        effects::plus_one_counter_on_target,
        "Remove a +1/+1 counter from this enchantment: Put a +1/+1 counter on target creature you control. Activate only as a sorcery and only once each turn.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])
    .sorcery_speed()
    .once_each_turn()],
    ..oracle::INVIGORATING_HOT_SPRING
};
