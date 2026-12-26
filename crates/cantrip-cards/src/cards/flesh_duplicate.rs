use cantrip_api::*;
use cantrip_mechanics::{copy, vanishing};
use cantrip_oracle as oracle;

/// Vanishing 3 (CR 702.63a), as the copy's exception adds it (CR 707.9a): the time counters it enters with and both abilities.
pub static EXCEPTION: CardDef = CardDef {
    name: "Flesh Duplicate (copy exception)",
    enters: Some(vanishing::enters::<3>),
    abilities: &[vanishing::UPKEEP, vanishing::LAST_REMOVED],
    text: "Vanishing 3 (This permanent enters with three time counters on it. At the beginning of your upkeep, remove a time counter from it. When the last is removed, sacrifice it.)",
    ..CardDef::BLANK
};

/// `values` with vanishing 3 added: the exception's text has the time counters it enters with, and its two triggered abilities are each added as
/// one, which `Copiable::with_text` leaves out.
fn with_vanishing_3(q: &dyn Query, values: Copiable) -> Copiable {
    let card = q.card_id(&EXCEPTION);
    (0..EXCEPTION.abilities.len()).fold(values.with_text(card), |values, index| values.with_ability(AbilityRef { card, index: index as _ }))
}

/// Whether `creature` has vanishing now, with a number or without (CR 702.63a-b): one of its abilities is vanishing's.
fn has_vanishing(q: &dyn Query, creature: ObjectId) -> bool {
    q.chars(creature).abilities().any(|ability| q.triggered_ability(ability).is_some_and(|def| def.text.starts_with("Vanishing")))
}

/// "You may have this creature enter as a copy of any creature on the battlefield, except it has vanishing 3 if that creature doesn't have
/// vanishing" (CR 614.1c, 707.2, 707.9a): a choice, not a target (CR 608.2d). A copy of a creature with vanishing has that creature's.
fn enter_as_copy(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    let candidates = copy::others_on_the_battlefield(g, entry, |c| c.is(CardType::Creature));
    let judge = |g: &mut dyn Game, _: &Entering, copied: ObjectId, values: Copiable| {
        (if has_vanishing(g, copied) { values } else { with_vanishing_3(g, values) }, CopyAlso::NONE)
    };
    copy::enter_as_copy_judging(g, entry, &candidates, judge, &copy::COPY_AS_ENTERS).map(|_| ())
}

pub static CARD: CardDef = CardDef { enters_as_copy: Some(enter_as_copy), ..oracle::FLESH_DUPLICATE };

pub static EXTRA: &[&CardDef] = &[&EXCEPTION];
