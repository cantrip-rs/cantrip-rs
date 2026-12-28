use cantrip_api::*;
use cantrip_mechanics::bloodthirst::bloodthirst;
use cantrip_mechanics::{choose, statics, triggers};
use cantrip_oracle as oracle;

/// "Creatures with mana value of that quality can't block this turn" (CR 611.2c): a rule of the game, so a creature that
/// enters or changes its mana value later in the turn is judged too. The quality is the rule's value: 1 for odd.
fn creatures_of_that_quality(q: &dyn Query, _: &Asker, _: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature) && q.mana_value(id) % 2 == q.replacement_value()
}

/// "Choose odd or even." (CR 608.2d), as the ability resolves.
fn choose_and_forbid(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let card = g.card_id(&CARD);
    let odd = choose::odd_or_even(g, item.controller, item.object, card)?;
    g.add_lasting_rule_with_value(item, 0, Target::None, u32::from(odd), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    labels: choose::ODD_OR_EVEN,
    abilities: &[triggered(
        triggers::YOU_ATTACK,
        choose_and_forbid,
        "Whenever you attack, choose odd or even. Creatures with mana value of that quality can't block this turn.",
    )],
    lasting_rules: &[LastingRule {
        text: "Creatures with mana value of the chosen quality can't block this turn.",
        rule: LastingRuleKind::CantBlock,
        applies: creatures_of_that_quality,
    }],
    statics: &[static_ability(
        Layer::Ability,
        statics::other_colorless_creatures_you_control,
        statics::grant_delayed_ability,
        "Each other colorless creature you control has bloodthirst 2.",
    )],
    delayed: &[bloodthirst::<2>()],
    ..oracle::TWINS_OF_DISCORD
};
