use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Creatures" (CR 611.2c): each creature, asked as the rule is read, so a creature that arrives later is one too.
fn creatures(q: &dyn Query, _: &Asker, _: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature)
}

/// "Creatures can't block this turn." (CR 509.1b, 611.2c): a rule about every creature, as the lasting rule of the card (index 0).
fn creatures_cant_block(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_lasting_rule(item, 0, Target::None, Duration::EndOfTurn);
    Ok(())
}

/// Order: "Exile target attacking creature." (CR 701.13a, 506.4): an opponent's or your own attacking creature.
pub static ORDER: CardDef = CardDef { spell: spell(&[targets::ATTACKING_CREATURE], effects::exile_first_target), ..oracle::ORDER };

/// Chaos: "Creatures can't block this turn." (CR 509.1b).
pub static CHAOS: CardDef = CardDef {
    spell: spell(&[], creatures_cant_block),
    lasting_rules: &[LastingRule { text: "Creatures can't block this turn.", rule: LastingRuleKind::CantBlock, applies: creatures }],
    ..oracle::CHAOS
};

pub static CARD: CardDef = CardDef { split: Some((&ORDER, &CHAOS)), ..oracle::ORDER_CHAOS };

pub static EXTRA: &[&CardDef] = &[&ORDER, &CHAOS];
