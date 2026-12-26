use cantrip_api::*;
use cantrip_mechanics::copy;
use cantrip_oracle as oracle;

/// "If it's a creature, it enters with two additional +1/+1 counters on it" (CR 707.9e-f), asked of it as it enters.
const TWO_COUNTERS_ON_A_CREATURE: CountersIf = CountersIf { amount: 2, parts: &[(CounterKind::PlusOne, EnteringIs::Type(CardType::Creature))] };

/// "You may have Moritte enter as a copy of a permanent you control, except it's legendary and snow in addition to its other types and, if
/// it's a creature, it enters with two additional +1/+1 counters on it and has changeling" (CR 614.1c, 707.2, 707.9): a choice, not a
/// target (CR 608.2d). "If it's a creature" is asked of the permanent it would be with the rest of the copy effect applied (CR 707.9f): a
/// copy of a land that an effect made a creature isn't one, and a copy of an artifact under March of the Machines is.
fn enter_as_copy(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    let mut candidates = g.permanents_of(entry.controller);
    candidates.retain(|&id| id != entry.object);
    let judge = |g: &mut dyn Game, entry: &Entering, copied: ObjectId, values: Copiable| {
        let values = values.legendary().snow();
        let also = CopyAlso { counters: Some(TWO_COUNTERS_ON_A_CREATURE), ..CopyAlso::NONE };
        let mut copy = *entry;
        copy.enter_as_copy_of(copied, values, also);
        let creature = g.chars_as_enters(&copy).is(CardType::Creature);
        (if creature { values.with_keyword(Keyword::Changeling) } else { values }, also)
    };
    copy::enter_as_copy_judging(g, entry, &candidates, judge, &copy::COPY_AS_ENTERS).map(|_| ())
}

pub static CARD: CardDef = CardDef { enters_as_copy: Some(enter_as_copy), ..oracle::MORITTE_OF_THE_FROST };
