use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target spell that targets only a player" (CR 115.9c): a spell on the stack with one player as its target, chosen however many
/// times; two different players are two targets. An optional target not chosen (`Target::None`) is none.
fn spell_that_targets_only_a_player(q: &dyn Query, _: &Asker, t: Target) -> bool {
    q.state().stack.iter().any(|i| {
        let mut chosen = q.state().targets(i).iter().filter(|&&target| target != Target::None);
        let first = chosen.next();
        i.kind == StackKind::Spell && t == Target::Object(i.object) && matches!(first, Some(Target::Player(_))) && chosen.all(|target| Some(target) == first)
    })
}

/// "The new target must be a player." (CR 115.7a)
fn a_player(_: &dyn Query, t: Target) -> bool {
    matches!(t, Target::Player(_))
}

/// "Change the target of target spell that targets only a player. The new target must be a player." (CR 115.7a): the
/// target becomes another legal player, chosen by this spell's controller; if there is no other one, it is unchanged.
fn change_it_to_another_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    g.change_target_where(Target::Object(spell), item.controller, a_player)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(spell_that_targets_only_a_player)], change_it_to_another_player),
    ..oracle::REBOUND
};
