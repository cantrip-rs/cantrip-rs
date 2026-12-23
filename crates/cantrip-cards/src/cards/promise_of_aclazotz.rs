use cantrip_api::select::part;
use cantrip_api::*;
use cantrip_mechanics::select::{self, Selection};
use cantrip_mechanics::{effects, populate, sacrifice_one_of, tokens, triggers};
use cantrip_oracle as oracle;

/// "Non-Demon creature" (CR 205.3m): a creature that is no Demon as the layers made it, the word read through the text of the face that
/// asks, `source` (CR 612.2).
fn is_non_demon_creature(q: &dyn Query, source: ObjectId, id: ObjectId) -> bool {
    let chars = q.chars(id);
    chars.is(CardType::Creature) && !chars.has_subtype(q.words(source).subtype(Subtype::Demon))
}

fn non_demon_creature(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| is_non_demon_creature(q, choice.source, card))
}

/// One non-Demon creature or none, for the "you may sacrifice" of the end step.
const UP_TO_ONE_NON_DEMON_CREATURE: Selection =
    Selection::of(select::up_to(1), &[part(&(non_demon_creature as SelectFn), 0, "")]).called("non-Demon creature");

/// The Adventure (CR 716): "Sacrifice a non-Demon creature. If you do, create a 4/3 white and black Vampire Demon creature token with
/// flying." The sacrifice is mandatory when there is a creature to sacrifice; the token comes only if one was actually sacrificed.
fn foul_rebirth(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut eligible = g.permanents_of(item.controller);
    eligible.retain(|&id| is_non_demon_creature(&*g, item.object, id));
    let sacrificed = sacrifice_one_of(g, item.controller, item.object, 1, eligible)?;
    if !sacrificed.is_empty() {
        tokens::create(g, item.controller, &tokens::VAMPIRE_DEMON, 1)?;
    }
    Ok(())
}

pub static FOUL_REBIRTH: CardDef = CardDef {
    spell: spell(&[], foul_rebirth),
    ..oracle::FOUL_REBIRTH
};

/// "At the beginning of your end step, you may sacrifice a non-Demon creature. If you do, populate." (CR 701.21a, 701.36a): the
/// sacrifice is chosen as the trigger resolves and may be declined; populate happens only if a creature was actually sacrificed.
fn sacrifice_then_populate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::may_sacrifice(g, item.controller, item.object, UP_TO_ONE_NON_DEMON_CREATURE)?.is_empty() {
        populate::populate(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        sacrifice_then_populate,
        "At the beginning of your end step, you may sacrifice a non-Demon creature. If you do, populate.",
    )],
    adventure: Some(&FOUL_REBIRTH),
    ..oracle::PROMISE_OF_ACLAZOTZ
};

pub static EXTRA: &[&CardDef] = &[&FOUL_REBIRTH, &tokens::VAMPIRE_DEMON];
