use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "this creature can't be blocked this turn" (CR 509.1b, 611.2a), then "If that spell has mana value 5 or greater, put a +1/+1 counter on
/// this creature" (CR 202.3, 122.1): the mana value is read as the ability resolves, the spell being the trigger's subject (CR 608.2h).
fn cant_be_blocked_and_big_spell_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::this_cant_be_blocked_this_turn(g, item)?;
    g.end_sentence();
    let Target::Object(spell) = item.subject else { return Ok(()) };
    if g.mana_value(spell) >= 5 {
        effects::plus_one_counter_on_this(g, item)?;
    }
    Ok(())
}

/// "Magecraft \u{2014} Whenever you cast or copy an instant or sorcery spell, this creature can't be blocked this turn. If that spell has
/// mana value 5 or greater, put a +1/+1 counter on this creature." (CR 207.2c, 603.2, 509.1b, 122.1)
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::MAGECRAFT_ABOUT_THAT_SPELL,
        cant_be_blocked_and_big_spell_counter,
        "Magecraft \u{2014} Whenever you cast or copy an instant or sorcery spell, this creature can't be blocked this turn. If that spell has mana value 5 or greater, put a +1/+1 counter on this creature.",
    )],
    ..oracle::PRISMARI_APPRENTICE
};
