use cantrip_api::pay::{chosen, PayPart, PayParts, PayRule};
use cantrip_api::*;
use cantrip_mechanics::{behold, damage_target, targets};
use cantrip_oracle as oracle;

/// "Reveal a Dragon card from your hand or choose a Dragon you control" (CR 601.2h, 701.20a): what may be taken and what is shown
/// are behold's (CR 701.4a), the words are this card's.
static REVEAL_OR_CHOOSE: PayRule = PayRule {
    words: |_, p| format!("Reveal a {0} card from your hand or choose a {0} you control", p.called()),
    told: Some((CostPaymentKind::Reveal, Purpose::Choose)),
    ..chosen::BEHOLD
};

/// "Dragon's Fire deals 3 damage to target creature or planeswalker. If you revealed a Dragon card or chose a Dragon as you cast
/// this spell, Dragon's Fire deals damage equal to the power of that card or creature instead." (CR 614.1, 608.2h): the power is
/// read as this resolves, or as the card or creature last existed where it was; a noncreature or negative power deals nothing.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let chosen = g.history().spell_cost_objects(item.object, CostOrigin::Optional, CostPart(0)).next();
    let amount = match chosen {
        Some(dragon) => g.chars(dragon).power.unwrap_or(0).max(0) as u32,
        None => 3,
    };
    damage_target(g, item, 0, amount);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_OR_PLANESWALKER], effect),
    // "As an additional cost to cast this spell, you may ..." (CR 118.8).
    optional_cost: Some(OptionalCost::new(Cost {
        parts: PayParts::of(PayPart { filter: Some(behold::dragon), called: "Dragon", ..PayPart::new(&REVEAL_OR_CHOOSE, 1) }),
        ..Cost::NONE
    })),
    labels: &["Cast without revealing or choosing", "Reveal a Dragon card or choose a Dragon you control"],
    ..oracle::DRAGONS_FIRE
};
