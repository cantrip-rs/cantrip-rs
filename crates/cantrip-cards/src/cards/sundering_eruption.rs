use cantrip_api::*;
use cantrip_mechanics::lands::destroy_target_its_controller_may_fetch_basic;
use cantrip_mechanics::{lasting_rules, mana, targets};
use cantrip_oracle as oracle;

/// "Destroy target land. Its controller may search their library for a basic land card, put it onto the battlefield tapped,
/// then shuffle. Creatures without flying can't block this turn." (CR 701.8, 701.23, 509.1b, 611.2c): the last sentence
/// is a rule for the turn, so it reaches creatures that arrive or lose flying later.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    destroy_target_its_controller_may_fetch_basic(g, item, 0, true)?;
    g.end_sentence();
    lasting_rules::lasting_rule_this_turn(g, item)
}

pub static BACK: CardDef = CardDef {
    enters: Some(mana::enters_tapped_unless_pay_three_life),
    abilities: &[mana_ability(TAP, add(Mana::R), "{T}: Add {R}.")],
    ..oracle::VOLCANIC_FISSURE
};

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::LAND], effect),
    lasting_rules: &[LastingRule {
        text: "Creatures without flying can't block this turn.",
        rule: LastingRuleKind::CantBlock,
        applies: lasting_rules::creatures_without_flying,
    }],
    back: Some(&BACK),
    ..oracle::SUNDERING_ERUPTION
};
