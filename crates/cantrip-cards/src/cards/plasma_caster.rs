use cantrip_api::*;
use cantrip_mechanics::{attach, damage_target, effects, exile_target, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature that's blocking equipped creature" (CR 509.1g, 301.5): with this Equipment on nothing, or on a creature nothing blocks,
/// there is no such creature.
fn creature_blocking_equipped_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let Some(host) = q.obj(asker.source).attached_to else { return false };
    targets::creature_filter(q, asker, t) && t.object().is_some_and(|id| q.creatures_blocking(host).contains(&id))
}

/// "Flip a coin. If you win the flip, exile the chosen creature. Otherwise, this Equipment deals 1 damage to it." (CR 705.1, 705.2)
fn exile_or_burn_the_chosen_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.flip_coin(item.controller) {
        exile_target(g, item, 0);
    } else {
        damage_target(g, item, 0, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<1, 1>, "Equipped creature gets +1/+1.")],
    abilities: &[
        triggered(
            triggers::EQUIPPED_CREATURE_ATTACKS,
            effects::you_get_energy::<2>,
            "Whenever equipped creature attacks, you get {E}{E} (two energy counters).",
        ),
        ability(
            Cost::pay_energy(2),
            exile_or_burn_the_chosen_creature,
            "Pay {E}{E}: Choose target creature that's blocking equipped creature. Flip a coin. If you win the flip, exile the chosen creature. Otherwise, this Equipment deals 1 damage to it.",
        )
        .targets(&[target(creature_blocking_equipped_creature)]),
        attach::equip(mana("{2}"), "Equip {2}"),
    ],
    ..oracle::PLASMA_CASTER
};
