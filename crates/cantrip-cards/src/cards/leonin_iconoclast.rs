use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Enchantment creature an opponent controls": a creature an opponent controls that is an enchantment too (CR 115.1). Only this card
/// prints it.
fn enchantment_creature_an_opponent_controls(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE_AN_OPPONENT_CONTROLS.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).is(CardType::Enchantment))
}
const ENCHANTMENT_CREATURE_AN_OPPONENT_CONTROLS: TargetSpec = target(enchantment_creature_an_opponent_controls);

/// Heroic: "Whenever you cast a spell that targets this creature, destroy target enchantment creature an opponent controls." (CR 603.2,
/// 601.2c, 701.8). The target is chosen as the ability goes on the stack; with none to choose the ability is removed from it (CR 603.3d).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_A_SPELL_THAT_TARGETS_THIS,
        effects::destroy_first_target,
        "Heroic \u{2014} Whenever you cast a spell that targets this creature, destroy target enchantment creature an opponent controls.",
    )
    .targets(&[ENCHANTMENT_CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::LEONIN_ICONOCLAST
};
