use cantrip_api::*;
use cantrip_mechanics::{effects, fight, targets};
use cantrip_oracle as oracle;

/// "Target creature you control gets +1/+1 until end of turn. It fights target creature you don't control." (CR 611.2a, 701.14):
/// the pump comes first, so the fight is with the power it gives (CR 608.2c).
fn pump_then_fight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    fight::pump_first_target_then_it_fights_second(g, item, 1, 1);
    Ok(())
}

/// "Creatures with power 3 or less can't block this turn" (CR 509.1b, 611.2c): a rule of the game rather than an effect on the
/// creatures there, so it reaches creatures that arrive later and reads each one's power as blockers are declared.
fn power_three_or_less(q: &dyn Query, _: &Asker, _: Target, id: ObjectId) -> bool {
    let chars = q.chars(id);
    chars.is(CardType::Creature) && chars.power.unwrap_or(0) <= 3
}

fn small_creatures_cant_block(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_lasting_rule(item, 0, Target::None, Duration::EndOfTurn);
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(pump_then_fight, "Target creature you control gets +1/+1 until end of turn. It fights target creature you don't control.")
        .targets(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_YOU_DONT_CONTROL]),
    mode(effects::counter_first_target_unless_pays::<3>, "Counter target spell unless its controller pays {3}.").targets(&[targets::SPELL]),
    mode(small_creatures_cant_block, "Creatures with power 3 or less can't block this turn."),
]);

pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    lasting_rules: &[LastingRule { text: "Creatures with power 3 or less can't block this turn.", rule: LastingRuleKind::CantBlock, applies: power_three_or_less }],
    ..oracle::TEMUR_CHARM
};
