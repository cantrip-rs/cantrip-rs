use cantrip_api::*;
use cantrip_mechanics::{effects, ferocious, lasting_rules};
use cantrip_oracle as oracle;

/// "Barrage of Boulders deals 1 damage to each creature you don't control. Ferocious — If you control a creature with power 4
/// or greater, creatures can't block this turn." (CR 120.2, 608.2c, 207.2c): the condition is asked once, after the damage, and
/// the rule then covers every creature whenever a block is declared this turn (CR 611.2c, 509.1b).
fn barrage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature_opponents_control(g, item, 1);
    g.end_sentence();
    if ferocious::you_control(g, item.controller) {
        lasting_rules::lasting_rule_this_turn(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], barrage),
    lasting_rules: &[LastingRule { text: "Creatures can't block this turn.", rule: LastingRuleKind::CantBlock, applies: lasting_rules::every_creature }],
    ..oracle::BARRAGE_OF_BOULDERS
};
