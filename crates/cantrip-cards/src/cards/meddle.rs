use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "If target spell has only one target and that target is a creature, change that spell's target to another creature"
/// (CR 115.7a): both are judged as this resolves, so any spell may be targeted. The controller of this spell chooses, among the
/// other creatures that are legal targets for that spell; with none, its target stays as it is.
fn meddle(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    let aimed_at_one_creature = g.state().stack.iter().any(|i| {
        i.kind == StackKind::Spell
            && i.object == spell
            && targets::has_a_single_target(&*g, i)
            && g.state().targets(i).iter().any(|&t| targets::is_a_creature(&*g, t))
    });
    if !aimed_at_one_creature {
        return Ok(());
    }
    g.change_target_where(Target::Object(spell), item.controller, targets::is_a_creature)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL], meddle), ..oracle::MEDDLE };
