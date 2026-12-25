use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target spell or ability that targets only this creature" (CR 115.9c): every target it has is the source of this ability, however
/// many times it is chosen. It is a target whether or not another creature could be its new target (CR 115.7a).
fn spell_or_ability_that_targets_only_this_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let only_this_creature = |item: &StackItem| targets::targets_only(q, item, Target::Object(asker.source));
    let stack = &q.state().stack;
    match t {
        Target::Object(id) => stack.iter().any(|i| i.kind == StackKind::Spell && i.object == id && only_this_creature(i)),
        Target::Ability(serial) => stack.iter().any(|i| i.kind != StackKind::Spell && i.serial == serial && only_this_creature(i)),
        _ => false,
    }
}

/// "Change the target ... The new target must be a creature" (CR 115.7a): the controller of this ability chooses another creature
/// that is a legal target for the spell or ability, and with none its target stays as it is.
fn change_it_to_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.change_target_where(item.target(0), item.controller, targets::is_a_creature)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{U}"),
        change_it_to_a_creature,
        "{U}: Change the target of target spell or ability that targets only this creature. The new target must be a creature.",
    )
    .targets(&[target(spell_or_ability_that_targets_only_this_creature)])],
    ..oracle::SILVER_WYVERN
};
