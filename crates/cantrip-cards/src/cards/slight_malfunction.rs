use cantrip_api::*;
use cantrip_mechanics::{damage_each_target, effects, targets};
use cantrip_oracle as oracle;

/// "Roll a six-sided die. When you do, ..." (CR 706.2, 603.12): the reflexive ability carries the result as its count, which its
/// targets are "up to"; a result below 0 is none (CR 107.1b).
fn roll(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = u32::try_from(g.roll_die(item.controller, 6).result).unwrap_or(0);
    g.reflexive_trigger_counted(item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), Target::None, x);
    Ok(())
}

/// "Slight Malfunction deals 1 damage to each of up to X target creatures, where X is the result." (CR 608.2b)
fn one_to_each_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_each_target(g, item, 1);
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(effects::destroy_first_target, "Destroy target artifact.").targets(&[targets::ARTIFACT]),
    mode(roll, "Roll a six-sided die. When you do, Slight Malfunction deals 1 damage to each of up to X target creatures, where X is the result."),
]);

pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    delayed: &[delayed_trigger(one_to_each_target, "When you do, Slight Malfunction deals 1 damage to each of up to X target creatures, where X is the result.")
        .targets(&[targets::CREATURE.between(0, TargetSpec::COUNTED)])],
    ..oracle::SLIGHT_MALFUNCTION
};
