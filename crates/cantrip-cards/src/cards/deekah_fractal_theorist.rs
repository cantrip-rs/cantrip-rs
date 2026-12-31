use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a 0/0 green and blue Fractal creature token. Put X +1/+1 counters on it, where X is that spell's mana value." (CR 111.1,
/// 122.1, 202.3, 608.2h): the counters are put on after the token is made, so with X of 0 it is a 0/0 for a moment and the
/// state-based actions put it into the graveyard (CR 704.5f).
fn create_fractal_sized_by_the_spell(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    let x = g.mana_value(spell) as i32;
    tokens::create_with_counters(g, item.controller, &tokens::FRACTAL, x)?;
    Ok(())
}

/// "Magecraft \u{2014} Whenever you cast or copy an instant or sorcery spell, create a 0/0 green and blue Fractal creature token. Put X
/// +1/+1 counters on it, where X is that spell's mana value." (CR 207.2c, 603.2, 111.1, 122.1)
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::MAGECRAFT_ABOUT_THAT_SPELL,
            create_fractal_sized_by_the_spell,
            "Magecraft \u{2014} Whenever you cast or copy an instant or sorcery spell, create a 0/0 green and blue Fractal creature token. Put X +1/+1 counters on it, where X is that spell's mana value.",
        ),
        ability(cost("{3}{U}"), effects::target_creature_cant_be_blocked_this_turn, "{3}{U}: Target creature token can't be blocked this turn.")
            .targets(&[targets::CREATURE_TOKEN]),
    ],
    ..oracle::DEEKAH_FRACTAL_THEORIST
};

pub static EXTRA: &[&CardDef] = &[&tokens::FRACTAL];
