use cantrip_api::*;
use cantrip_mechanics::{combat, targets};
use cantrip_oracle as oracle;

/// "Can't be blocked except by artifact creatures and/or red creatures" (CR 509.1b): asked of each block of `on` as blockers are
/// declared. A blocker is a creature already, so it is allowed if it is an artifact or red, the color a word of the ability's
/// text (CR 612.2), which the engine answers for `on`.
fn except_by_artifact_or_red(q: &dyn Query, on: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    on != attacker || q.chars(blocker).is(CardType::Artifact) || q.chars(blocker).colors.has(q.words(on).color(Color::Red))
}

/// The `LastingBlockRule` of `except_by_artifact_or_red`, named by this card's restriction (index 0).
const ARTIFACT_OR_RED_BLOCKERS: LastingBlockRule =
    LastingBlockRule { text: "Can't be blocked except by artifact creatures and/or red creatures", allows: except_by_artifact_or_red };

pub static CARD: CardDef = CardDef {
    lasting_block_rules: &[ARTIFACT_OR_RED_BLOCKERS],
    abilities: &[ability(
        cost("{1}{R}").and(TAP).and(discard_cards(1)),
        combat::target_creature_gets_its_block_rule_this_turn,
        "{1}{R}, {T}, Discard a card: Target creature can't be blocked this turn except by artifact creatures and/or red creatures.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::FIREFRIGHT_MAGE
};
