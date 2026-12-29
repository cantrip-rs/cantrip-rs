use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target enchantment creature" (CR 115.1): a creature on the battlefield, whoever controls it, that is also an enchantment.
fn enchantment_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).is(CardType::Enchantment))
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{5}{G}"),
        effects::plus_one_counters_on_first_target_that_gains_until_end_of_turn::<1, { Keywords::of(&[Keyword::Trample]).0 }>,
        "{5}{G}: Put a +1/+1 counter on target enchantment creature. It gains trample until end of turn.",
    )
    .targets(&[target(enchantment_creature)])],
    ..oracle::BEARER_OF_MEMORY
};
