use cantrip_api::*;
use cantrip_mechanics::replacements::{twice_that_many_plus_one_counters, twice_that_many_tokens};
use cantrip_oracle as oracle;

/// "If one or more tokens would be created" (CR 111.1, 614.1a): anyone's tokens.
fn tokens_would_be_created(_: &dyn Query, _: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::TokenCreation(t) if t.count > 0)
}

/// "If one or more +1/+1 counters would be put on a creature" (CR 122.6, 614.1a): any player's creature, one entering
/// with them included, judged as it would exist there (CR 614.12).
fn plus_one_counters_on_a_creature(q: &dyn Query, _: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Counters(c)
        if c.counts[CounterKind::PlusOne as usize] > 0
            && (c.entering || q.is_on_battlefield(c.object))
            && q.chars(c.object).is(CardType::Creature))
}

pub static CARD: CardDef = CardDef {
    // Each applies once to an event (CR 614.5), so two of this make four times as many (ruling 2013-10-17).
    replacements: &[
        replacement(ReplacementKind::TokenCreation, tokens_would_be_created, twice_that_many_tokens, "twice that many tokens are created"),
        replacement(ReplacementKind::Counters, plus_one_counters_on_a_creature, twice_that_many_plus_one_counters, "puts twice that many +1/+1 counters instead"),
    ],
    ..oracle::PRIMAL_VIGOR
};
