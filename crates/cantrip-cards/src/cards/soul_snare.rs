use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature that's attacking you or a planeswalker you control" (CR 115.1, 506.4c): a creature on the battlefield that
/// is attacking the ability's controller, or a planeswalker they control now. One attacking a battle, or a planeswalker that has
/// since left or changed controller, is not a target, whoever its defending player is.
fn creature_attacking_you_or_your_planeswalker_filter(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let attacks_you_or_yours = |attacked: Target| match attacked {
        Target::Player(p) => p == asker.controller,
        Target::Object(o) => q.is_on_battlefield(o) && q.controller(o) == asker.controller && q.chars(o).is(CardType::Planeswalker),
        _ => false,
    };
    targets::creature_filter(q, asker, t)
        && matches!(t, Target::Object(id) if q.state().attackers.iter().any(|a| a.id == id && attacks_you_or_yours(a.target)))
}

const CREATURE_ATTACKING_YOU_OR_YOUR_PLANESWALKER: TargetSpec = target(creature_attacking_you_or_your_planeswalker_filter);

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{W}").and(SACRIFICE_THIS),
        effects::exile_first_target,
        "{W}, Sacrifice this enchantment: Exile target creature that's attacking you or a planeswalker you control.",
    )
    .targets(&[CREATURE_ATTACKING_YOU_OR_YOUR_PLANESWALKER])],
    ..oracle::SOUL_SNARE
};
