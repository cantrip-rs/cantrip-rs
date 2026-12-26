use cantrip_api::*;
use cantrip_mechanics::{morph, targets};
use cantrip_oracle as oracle;

/// "If target spell has only one target and that target is this creature, change that spell's target to another creature." (CR 115.7a): judged
/// as the ability resolves. The controller of the ability chooses a creature that is a legal target for the spell; with none, it stays.
fn change_its_target_to_another_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    let this = Target::Object(item.object);
    let targets_only_this = g.state().stack.iter().any(|on_stack| {
        on_stack.kind == StackKind::Spell && on_stack.object == spell && g.state().targets(on_stack).iter().filter(|&&t| t != Target::None).eq([&this])
    });
    if !targets_only_this {
        return Ok(());
    }
    g.change_target_where(Target::Object(spell), item.controller, targets::is_a_creature)
}

pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{4}{U}")), "Morph {4}{U}")],
    abilities: &[ability(
        cost("{U}"),
        change_its_target_to_another_creature,
        "{U}: If target spell has only one target and that target is this creature, change that spell's target to another creature.",
    )
    .targets(&[targets::SPELL])],
    ..oracle::QUICKSILVER_DRAGON
};
