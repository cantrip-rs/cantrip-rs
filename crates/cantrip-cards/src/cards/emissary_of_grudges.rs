use cantrip_api::*;
use cantrip_mechanics::{choose, targets};
use cantrip_oracle as oracle;

/// Who controls the spell or ability `target` on the stack (CR 112.2, 113.8).
fn its_controller(q: &dyn Query, target: Target) -> Option<PlayerId> {
    match target {
        Target::Object(spell) => Some(q.controller(spell)),
        Target::Ability(serial) => q.state().stack.iter().find(|i| i.kind != StackKind::Spell && i.serial == serial).map(|i| i.controller),
        _ => None,
    }
}

/// "Choose new targets for target spell or ability if it's controlled by the chosen player and if it targets you or a permanent
/// you control": both are judged as this resolves (CR 608.2c), and the new targets are chosen as CR 115.7d has it.
fn redirect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (target, you) = (item.target(0), item.controller);
    let q: &dyn Query = g;
    let chosen = item.revealed_player().is_some_and(|chosen| its_controller(q, target) == Some(chosen));
    let at_you = targets::spell_or_ability_with_a_target(q, target, |t| match t {
        Target::Player(p) => p == you,
        Target::Object(id) => targets::permanent(q, id) && q.controller(id) == you,
        _ => false,
    });
    if chosen && at_you { g.choose_new_targets(target, you) } else { Ok(()) }
}

pub static CARD: CardDef = CardDef {
    enters: Some(choose::secretly_choose_an_opponent),
    abilities: &[ability(
        REVEAL_SECRET_PLAYER,
        redirect,
        "Reveal the player you chose: Choose new targets for target spell or ability if it's controlled by the chosen player and if it targets you or a permanent you control. Activate only once.",
    )
    .targets(&[targets::SPELL_OR_ABILITY])
    .once()],
    ..oracle::EMISSARY_OF_GRUDGES
};
