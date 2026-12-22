use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a 1/1 colorless Spirit creature token" (CR 111.1).
fn make_spirit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SPIRIT_1_1_COLORLESS, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::SPIRIT_OR_ARCANE_SPELL_YOU_CAST,
            effects::may_put_a_counter_on_this::<{ CounterKind::Ki as usize }>,
            "Whenever you cast a Spirit or Arcane spell, you may put a ki counter on this artifact.",
        ),
        ability(
            cost("{2}").and(TAP).and(remove_counters(CounterKind::Ki, 1)),
            make_spirit,
            "{2}, {T}, Remove a ki counter from this artifact: Create a 1/1 colorless Spirit creature token.",
        ),
    ],
    ..oracle::BAKU_ALTAR
};

pub static EXTRA: &[&CardDef] = &[&tokens::SPIRIT_1_1_COLORLESS];
