use cantrip_api::*;
use cantrip_mechanics::{lasting_rules, targets};
use cantrip_oracle as oracle;

/// The rule reads who controls the creatures as it is asked, so it reaches ones that come under the player's control later in
/// the turn (CR 611.2c).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{B}{B}").and(TAP).and(discard_cards(1)),
        lasting_rules::about_target_player_this_turn,
        "{1}{B}{B}, {T}, Discard a card: Creatures target player controls attack this turn if able.",
    )
    .targets(&[targets::PLAYER])],
    lasting_rules: &[LastingRule {
        text: "Creatures target player controls attack this turn if able.",
        rule: LastingRuleKind::MustAttack,
        applies: lasting_rules::creatures_that_player_controls,
    }],
    ..oracle::INSTIGATOR
};
