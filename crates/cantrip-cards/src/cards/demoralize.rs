use cantrip_api::*;
use cantrip_mechanics::{effects, lasting_rules, threshold};
use cantrip_oracle as oracle;

/// "All creatures gain menace until end of turn" changes the creatures on the battlefield as the spell resolves and none that
/// arrives later (CR 611.2c). "Creatures can't block this turn" changes no characteristic: it is a rule of the game for the rest of
/// the turn, so it stops a creature that arrives later too (CR 611.2c, 509.1b). The threshold is read once, as the spell resolves.
fn demoralize(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::all_creatures_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Menace]).0 }>(g, item)?;
    g.end_sentence();
    if threshold(g, item.controller) {
        lasting_rules::lasting_rule_this_turn(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], demoralize),
    lasting_rules: &[LastingRule { text: "Creatures can't block this turn.", rule: LastingRuleKind::CantBlock, applies: lasting_rules::every_creature }],
    ..oracle::DEMORALIZE
};
