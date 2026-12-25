use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, tokens, triggers};
use cantrip_oracle as oracle;

/// "White creature spells you cast cost {1} less to cast" (the shared cost reduction in cantrip-mechanics, CR 601.2f, 118.7a) and
/// "Whenever you cast a creature spell, create a 1/1 white Warrior creature token with vigilance." The trigger fires for any
/// creature spell as it is cast, of any color, and resolves before that spell.
pub static CARD: CardDef = CardDef {
    cost_changes: &[cost_reduction::colored_creature_spells_you_cast_cost_one_less::<{ cost_reduction::color(Color::White) }>],
    abilities: &[triggered(
        triggers::CREATURE_SPELL_YOU_CAST,
        tokens::create_a_vigilant_warrior,
        "Whenever you cast a creature spell, create a 1/1 white Warrior creature token with vigilance.",
    )],
    ..oracle::OKETRAS_MONUMENT
};

pub static EXTRA: &[&CardDef] = &[&tokens::WARRIOR_1_1_WHITE];
