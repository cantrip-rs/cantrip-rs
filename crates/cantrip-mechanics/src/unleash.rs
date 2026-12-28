//! Unleash (CR 702.98a), two static abilities: "You may have this permanent enter with an additional +1/+1 counter on it"
//! and "This permanent can't block as long as it has a +1/+1 counter on it." Bloodfray Giant, Carnival Hellsteed, Dead
//! Reveler, Gore-House Chainwalker, Rakdos Cackler, Rakdos Drake, Spawn of Rix Maadi, Splatter Thug and Thrill-Kill
//! Assassin print it.
//!
//! A card with unleash has `enters: Some(unleash::enters)` and lists `CANT_BLOCK` among its `statics`.

use crate::statics::itself;
use cantrip_api::*;

const UNLEASH: Question = Question::new(
    "Unleash",
    "have it enter with a +1/+1 counter?",
    "It can't block as long as it has a +1/+1 counter on it",
    "Enter with a +1/+1 counter",
    "Enter without a counter",
);

/// "You may have this creature enter with an additional +1/+1 counter on it" (CR 614.1c, 122.6): the counter is on it as it
/// enters, so it is never without it on the battlefield.
pub fn enters(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    if g.ask(entering.controller, RequestKind::May { source: entering.object, purpose: Purpose::Ask(&UNLEASH) })? == Answer::Yes {
        entering.counters[CounterKind::PlusOne as usize] += 1;
    }
    Ok(())
}

/// "... as long as it has a +1/+1 counter on it" (CR 613.1f, asked again whenever characteristics are computed): only the source
/// itself, while it has a +1/+1 counter on it, whatever put it there. The `CANT_BLOCK` line and Chaos Imps' trample line use it.
pub fn itself_with_a_plus_counter(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    itself(q, source, affected, so_far) && q.state().obj(source).counters(CounterKind::PlusOne) > 0
}

fn cant_block(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::CantBlock);
}

pub const CANT_BLOCK: StaticDef =
    static_ability(Layer::Ability, itself_with_a_plus_counter, cant_block, "This creature can't block as long as it has a +1/+1 counter on it.");

/// "... as long as it has a +1/+1 counter on it" for another permanent of `SUBTYPE` (a `lands::sub`) that this ability's
/// controller controls, to which "Other [subtype]s you control have unleash" gives it (CR 702.98a, 613.1f). The word is read
/// through the source's words (CR 612.2).
fn other_of_subtype_with_a_plus_counter<const SUBTYPE: u16>(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    crate::statics::other_creatures_of_subtype_you_control::<SUBTYPE>(q, source, affected, so_far) && q.state().obj(affected).counters(CounterKind::PlusOne) > 0
}

/// The "can't block" half of "Other [subtype]s you control have unleash" (CR 702.98a). Tesak, Judith's Hellhound (Dogs)
/// prints it, with `others_may_enter_with_a_counter`.
pub const fn others_cant_block<const SUBTYPE: u16>(text: &'static str) -> StaticDef {
    static_ability(Layer::Ability, other_of_subtype_with_a_plus_counter::<SUBTYPE>, cant_block, text)
}

fn another_of_subtype_would_enter<const SUBTYPE: u16>(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    let word = crate::lands::word(q, asker.source, SUBTYPE);
    matches!(proposal, Proposal::ZoneChange(z)
        if z.to.is(ZoneKind::Battlefield) && z.object != asker.source && z.controller == asker.controller && q.chars(z.object).has_subtype(word))
}

fn with_a_counter(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::ZoneChange(z) = proposal {
        z.counters[CounterKind::PlusOne as usize] += 1;
    }
}

/// The "may enter with a +1/+1 counter" half of "Other [subtype]s you control have unleash" (CR 702.98a, 614.1c): another
/// permanent about to enter under this ability's controller that is one as it would exist there (CR 614.12) may have the
/// counter, from any zone it enters from. A creature that prints unleash too has two instances, and chooses for each (CR
/// 616.1). "You may" is asked of the controller as the effect would apply. Tesak, Judith's Hellhound prints it.
pub const fn others_may_enter_with_a_counter<const SUBTYPE: u16>(hint: &'static str) -> ReplacementDef {
    ReplacementDef { optional: Some(&UNLEASH), ..replacement(ReplacementKind::ZoneChange, another_of_subtype_would_enter::<SUBTYPE>, with_a_counter, hint) }
}
