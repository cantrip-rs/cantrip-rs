use cantrip_api::*;
use cantrip_mechanics::{effects, lasting_rules};
use cantrip_oracle as oracle;

/// "Gain control of all permanents you own." (CR 108.3, 611.2a, 613.1b): every permanent whose owner is the caster,
/// taken together by one effect with no end. One the caster already controls is among them: the new effect outlasts any that
/// would hand it over later, by its later timestamp (CR 613.7).
fn take_back_permanents_you_own(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let owned: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.state().obj(id).owner == item.controller)
        .collect();
    g.gain_control_of_all(item.object, &owned, item.controller, Duration::Indefinite);
    Ok(())
}

/// "Choose one —" (CR 700.2): the mode is chosen as the spell is cast and its effect is applied as it resolves (CR 608.2c).
/// "Creatures without flying can't block this turn." (CR 509.1b, 611.2c) is the lasting rule of the card's first entry.
/// "Gruul Charm deals 3 damage to each creature with flying." (CR 120.3) is one damage event for every such creature.
static MODAL: ModalDef = modes(&[
    // Creatures without flying can't block this turn (CR 611.2c): the rule's set is read as it is applied.
    mode(lasting_rules::lasting_rule_this_turn, "Creatures without flying can't block this turn."),
    // Gain control of all permanents you own.
    mode(take_back_permanents_you_own, "Gain control of all permanents you own."),
    // Three damage to each creature with flying, the source included if it has flying.
    mode(|g, item| effects::damage_each_creature_with_flying(g, item, 3), "Gruul Charm deals 3 damage to each creature with flying."),
]);

pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    lasting_rules: &[LastingRule {
        text: "Creatures without flying can't block this turn.",
        rule: LastingRuleKind::CantBlock,
        applies: lasting_rules::creatures_without_flying,
    }],
    ..oracle::GRUUL_CHARM
};
