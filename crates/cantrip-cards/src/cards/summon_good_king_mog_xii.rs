use cantrip_api::*;
use cantrip_mechanics::{choose, delayed, effects, select, tokens, triggers::NONCREATURE_SPELL_YOU_CAST};
use cantrip_oracle as oracle;

/// I: "Create two 1/2 white Moogle creature tokens with lifelink." (CR 111.1)
fn create_two_moogles(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::MOOGLE_1_2_LIFELINK, 2)?;
    Ok(())
}

/// II, III: "Whenever you cast a noncreature spell this turn, ..." is a delayed triggered ability for the rest of the turn
/// (CR 603.7b), controlled by the chapter's controller (CR 603.7e).
fn watch_for_noncreature_spells(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    delayed::this_turn(g, item, item.object);
    Ok(())
}

/// "Create a token that's a copy of a non-Saga token you control." (CR 608.2d, 707.2): not a target, chosen as it resolves; the
/// only one without a question, and nothing with none. Saga is read through the words of this card's text (CR 612.2).
fn copy_a_non_saga_token(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let saga = g.words(item.object).subtype(Subtype::Saga);
    let mut candidates = g.permanents_of(you);
    candidates.retain(|&id| g.obj(id).token && !g.chars(id).has_subtype(saga));
    if candidates.len() > 1 {
        let rule = select::Selection::new(select::exactly(1)).called("non-Saga token");
        candidates = choose::select(g, you, item.object, Purpose::Choose, candidates, rule)?;
    }
    if let Some(&token) = candidates.first() {
        g.create_token_copies(token, you, 1)?;
    }
    Ok(())
}

/// IV: "Put two +1/+1 counters on each other Moogle you control." (CR 122.1)
fn counters_on_the_other_moogles(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counters_on_each_other_of_subtype_you_control(g, item, Subtype::Moogle, CounterKind::PlusOne, 2);
    Ok(())
}

const II_III: &str = "II, III \u{2014} Whenever you cast a noncreature spell this turn, create a token that's a copy of a non-Saga token you control.";

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, create_two_moogles, "I \u{2014} Create two 1/2 white Moogle creature tokens with lifelink."),
        chapter(2, watch_for_noncreature_spells, II_III),
        chapter(3, watch_for_noncreature_spells, II_III),
        chapter(4, counters_on_the_other_moogles, "IV \u{2014} Put two +1/+1 counters on each other Moogle you control."),
    ],
    delayed: &[triggered(
        NONCREATURE_SPELL_YOU_CAST,
        copy_a_non_saga_token,
        "Whenever you cast a noncreature spell this turn, create a token that's a copy of a non-Saga token you control.",
    )],
    ..oracle::SUMMON_GOOD_KING_MOG_XII
};

pub static EXTRA: &[&CardDef] = &[&tokens::MOOGLE_1_2_LIFELINK];
