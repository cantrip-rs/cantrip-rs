use cantrip_api::*;
use cantrip_mechanics::{effects, lasting_rules};
use cantrip_oracle as oracle;

/// "Exile all graveyards. Players can't cast noncreature spells this turn. Exile Calamity's Wake." (CR 406.2, 101.2, 611.2a,
/// 608.2c): the ban is about every player, its caster too. The spell is on the stack as the graveyards are emptied, and goes to
/// exile as its last instruction.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::exile_all_graveyards(g);
    g.end_sentence();
    lasting_rules::lasting_rule_this_turn(g, item)?;
    g.end_sentence();
    g.exile(item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    lasting_rules: &[LastingRule {
        text: "Players can't cast noncreature spells this turn.",
        rule: LastingRuleKind::CantBeCast,
        applies: lasting_rules::noncreature_spells,
    }],
    ..oracle::CALAMITYS_WAKE
};
