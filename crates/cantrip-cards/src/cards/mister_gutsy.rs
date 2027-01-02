use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, create X Junk tokens, where X is the number of +1/+1 counters on it" (CR 111.1, 608.2h, 400.7): the
/// +1/+1 counters alone, as it last was on the battlefield; with none, no token.
fn junk_for_its_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.obj(item.object).counters(CounterKind::PlusOne);
    tokens::create(g, item.controller, &tokens::JUNK, x as u32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_CAST_AN_AURA_OR_EQUIPMENT_SPELL,
            effects::plus_one_counter_on_this,
            "Whenever you cast an Aura or Equipment spell, put a +1/+1 counter on this creature.",
        ),
        triggered(
            triggers::THIS_DIES,
            junk_for_its_counters,
            "When this creature dies, create X Junk tokens, where X is the number of +1/+1 counters on it.",
        ),
    ],
    ..oracle::MISTER_GUTSY
};

pub static EXTRA: &[&CardDef] = &[&tokens::JUNK];
