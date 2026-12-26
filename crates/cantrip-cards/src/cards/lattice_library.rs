use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "When this enchantment enters and whenever you cast your first spell with {X} in its mana cost each turn" (CR 603.2, 603.6a): one
/// ability with two events. The first such spell is the first cast this turn, whether or not this enchantment was there to see it (the
/// ruling): its own controller cast no other before it (`casts_by`), this enchantment's own spell included.
fn this_enters_or_you_cast_your_first_spell_with_x(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    if let Some(entered) = triggers::this_enters(q, me.source, event) {
        return Some(entered);
    }
    let fired = triggers::you_cast_a_spell_with_x_in_its_mana_cost(q, me, event)?;
    let Target::Object(spell) = fired.subject else { return None };
    if q.history().casts_by(me.controller).any(|c| c.spell != spell && q.mana_cost(c.spell).x > 0) {
        return None;
    }
    Some(fired)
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
