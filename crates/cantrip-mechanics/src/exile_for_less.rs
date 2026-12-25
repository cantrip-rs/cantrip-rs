//! "As an additional cost to cast this spell, you may exile any number of [color] cards from your hand. This spell costs {2} less to
//! cast for each card exiled this way" (CR 601.2b, 601.2f, 118.7a).

use cantrip_api::pay::{Act, Does, Less, PayRule, Take, Zones};
use cantrip_api::*;

/// The cards, other cards of the caster's hand that pass the part's filter, are chosen as the intention to pay is announced,
/// before X, so the total is determined knowing how many: {2} off for each, after any increase, never off colored mana. X is
/// announced from the value that pays for. They are exiled as the cost is paid (CR 601.2h); only how many was announced
/// (`Less::fixed`), so where the mana abilities activated while paying (CR 601.2g) changed which cards could pay, as many are
/// chosen again from those that can then. How many is no X: the spell's X is its {X}'s alone, and its mana value on the stack
/// counts that (CR 202.3e), whatever was paid. `words` is the cost as the card words it. March of Otherworldly Light (white cards)
/// and March of Swirling Mist (blue cards) print it.
pub const fn exile_cards_from_hand_for_two_less_each(words: fn(&dyn Query, &pay::Payment) -> String) -> PayRule {
    PayRule {
        does: Does::new(Act::Remove, Zones::HAND, Zones::EXILE),
        takes: |q, p| {
            let from = p.hand(q);
            let those: Vec<ObjectId> = from.iter().copied().filter(|&c| p.passes(q, c)).collect();
            Take { rule: Selection::listed(Count::UpTo(count_u32(those.len())), &from, those).or_fewer(), from, slots: Vec::new() }
        },
        less: Some(Less { by: |_, _, exiled| 2 * count_u32(exiled.len()), fixed: false }),
        pay: |g, p, chosen| {
            if !chosen.is_empty() {
                p.exile(g, chosen);
            }
            Ok(Some(chosen.to_vec()))
        },
        words,
        ..PayRule::NOTHING
    }
}
