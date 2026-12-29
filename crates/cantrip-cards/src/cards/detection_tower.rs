use cantrip_api::*;
use cantrip_mechanics::lasting_rules;
use cantrip_oracle as oracle;

/// "Creatures your opponents control": the set of the rule, asked as each target is chosen or judged again, so a creature that
/// comes under an opponent's control later in the turn is one too (CR 611.2c, the first ruling).
fn creatures_your_opponents_control(q: &dyn Query, asker: &Asker, _: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature) && q.controller(id) != asker.controller
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{1}").and(TAP),
            lasting_rules::lasting_rule_this_turn,
            "{1}, {T}: Until end of turn, your opponents and creatures your opponents control with hexproof can be the targets of spells and abilities you control as though they didn't have hexproof.",
        ),
    ],
    lasting_rules: &[LastingRule {
        text: "Until end of turn, your opponents and creatures your opponents control with hexproof can be the targets of spells and abilities you control as though they didn't have hexproof.",
        rule: LastingRuleKind::HexproofIgnoredForYou { players: true },
        applies: creatures_your_opponents_control,
    }],
    ..oracle::DETECTION_TOWER
};
