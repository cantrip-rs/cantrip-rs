use cantrip_api::*;
use cantrip_mechanics::{boast, effects};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "BecomeOnePlusGreatestPower",
    "have Arni's base power become 1 plus the greatest power among other creatures you control until end of turn?",
    "",
    "Become 1 plus",
    "Don't",
);

/// "You may have Arni's base power become 1 plus the greatest power among other creatures you control until end of turn." (CR 613.4b,
/// 611.2a, 608.2d): the choice is asked as the ability resolves. The greatest power is read then, over the other creatures you
/// control (0 if there are none, so the base power is 1), and it stays fixed for the turn. Only the power is set; toughness,
/// counters and pumps are left alone (CR 613.4c).
fn base_power_becomes_one_plus_the_greatest_other_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        let greatest = g
            .permanents_of(item.controller)
            .into_iter()
            .filter(|&id| id != item.object && g.chars(id).is(CardType::Creature))
            .filter_map(|id| g.chars(id).power)
            .max()
            .unwrap_or(0);
        g.add_effect(item.object, item.object, EffectKind::SetPower(1 + greatest), Duration::EndOfTurn);
    }
    Ok(())
}

/// "Boast — {1}: You may have Arni's base power become 1 plus the greatest power among other creatures you control until end of
/// turn." (Activate only if this creature attacked this turn and only once each turn.) Haste comes from the oracle. The timing is
/// `boast::ability`.
pub static CARD: CardDef = CardDef {
    abilities: &[boast::ability(
        "Boast \u{2014} {1}: You may have Arni's base power become 1 plus the greatest power among other creatures you control until end of turn. (Activate only if this creature attacked this turn and only once each turn.)",
        cost("{1}"),
        &[],
        base_power_becomes_one_plus_the_greatest_other_power,
    )],
    ..oracle::ARNI_BROKENBROW
};
