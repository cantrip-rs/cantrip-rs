use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "Scry 1. If that spell was all colors, create a 4/4 white Angel creature token with flying and vigilance." "Was": the
/// spell's colors as it is on the stack, or as it last was there if it has left it (CR 608.2h, 105.2). The scry comes first, for every
/// multicolored spell.
fn scry_then_angel_if_all_colors(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::scry_one(g, item)?;
    if let Some(spell) = item.subject.object() {
        if g.chars(spell).colors.iter().count() == 5 {
            tokens::create(g, item.controller, &tokens::ANGEL, 1)?;
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::MULTICOLORED_SPELL_YOU_CAST_ABOUT_IT,
            scry_then_angel_if_all_colors,
            "Whenever you cast a multicolored spell, scry 1. If that spell was all colors, create a 4/4 white Angel creature token with flying and vigilance.",
        ),
        // "{5}, {T}: Add {W}{U}{B}{R}{G}." (CR 605.1a, 106.1)
        mana_ability(cost("{5}, {T}"), add_each(&[Mana::W, Mana::U, Mana::B, Mana::R, Mana::G]), "{5}, {T}: Add {W}{U}{B}{R}{G}."),
    ],
    ..oracle::JENSON_CARTHALION_DRUID_EXILE
};

pub static EXTRA: &[&CardDef] = &[&tokens::ANGEL];
