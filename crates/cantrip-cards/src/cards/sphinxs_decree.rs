use cantrip_api::*;
use cantrip_mechanics::lasting_rules;
use cantrip_oracle as oracle;

/// One rule for each opponent, about the turn that player takes after this one (CR 611.2a): cast in an opponent's own turn, it says
/// nothing of that turn.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], lasting_rules::about_each_opponents_next_turn),
    lasting_rules: &[LastingRule {
        text: "Each opponent can't cast instant or sorcery spells during that player's next turn.",
        rule: LastingRuleKind::CantBeCast,
        applies: lasting_rules::instants_and_sorceries_in_their_next_turn,
    }],
    ..oracle::SPHINXS_DECREE
};
