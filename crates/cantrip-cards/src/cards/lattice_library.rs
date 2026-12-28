use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "When this enchantment enters and whenever you cast your first spell with {X} in its mana cost each turn" (CR 603.2, 603.6a): one
/// ability with two events, `this_enters` and `first_spell_with_x_you_cast`.
fn this_enters_or_you_cast_your_first_spell_with_x(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::this_enters(q, me.source, event).or_else(|| triggers::first_spell_with_x_you_cast(q, me, event))
}

/// "Create a 0/0 green and blue Fractal creature token. Put a number of +1/+1 counters on it equal to the number of study counters on
/// this enchantment" (CR 111.1, 122.1): the study counters as the ability resolves, or those it last had if it has left the
/// battlefield (CR 608.2h, the ruling).
fn create_fractal_with_study_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let study = {
        let q: &dyn Query = g;
        q.obj(item.object).counters(CounterKind::Study)
    };
    tokens::create_with_counters(g, item.controller, &tokens::FRACTAL, study)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_x_counters::<{ CounterKind::Study as usize }>),
    abilities: &[triggered(
        when_asked(EventMask(EventMask::ZONE_CHANGE.0 | EventMask::SPELL_CAST.0), this_enters_or_you_cast_your_first_spell_with_x),
        create_fractal_with_study_counters,
        "When this enchantment enters and whenever you cast your first spell with {X} in its mana cost each turn, create a 0/0 green and blue Fractal creature token. Put a number of +1/+1 counters on it equal to the number of study counters on this enchantment.",
    )],
    ..oracle::LATTICE_LIBRARY
};

pub static EXTRA: &[&CardDef] = &[&tokens::FRACTAL];
