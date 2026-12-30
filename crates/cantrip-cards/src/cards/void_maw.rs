use cantrip_api::pay::{Act, Does, PayPart, PayParts, PayRule, Take, Zones};
use cantrip_api::*;
use cantrip_mechanics::{effects, replacements};
use cantrip_oracle as oracle;

/// "Put a card exiled with this creature into its owner's graveyard" as a cost (CR 118.3, 602.2b): any card this object exiled (CR
/// 607.2b, 406.6), whoever owns it.
static PUT_A_CARD_EXILED_WITH_THIS_INTO_ITS_GRAVEYARD: PayRule = PayRule {
    does: Does::new(Act::Remove, Zones::EXILE, Zones::GRAVEYARD).counting(),
    takes: |q, p| Take { from: p.others(q.exiled_with(q.linked_to(&p.asker))), rule: p.exactly(p.n), slots: Vec::new() },
    pay: |g, _, chosen| Ok(Some(g.put_into_graveyard(chosen))),
    words: |_, _| "Put a card exiled with this creature into its owner's graveyard".into(),
    ..PayRule::NOTHING
};

/// "If another creature would die" (CR 614.1a, 700.4): any other creature, whoever controls it. One that would die together with
/// this creature is exiled too (the 2006-07-15 ruling).
fn another_creature_would_die(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z)
        if z.object != asker.source
            && z.from.is(ZoneKind::Battlefield)
            && z.to.is(ZoneKind::Graveyard)
            && q.chars(z.object).is(CardType::Creature))
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        Cost { parts: PayParts::of(PayPart::new(&PUT_A_CARD_EXILED_WITH_THIS_INTO_ITS_GRAVEYARD, 1)), ..Cost::NONE },
        effects::this_gets::<2, 2>,
        "Put a card exiled with this creature into its owner's graveyard: This creature gets +2/+2 until end of turn.",
    )],
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        another_creature_would_die,
        replacements::exile_instead_linked_apply,
        "exiles another creature instead of letting it die",
    )],
    ..oracle::VOID_MAW
};
