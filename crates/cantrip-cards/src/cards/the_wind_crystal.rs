use cantrip_api::*;
use cantrip_mechanics::replacements::GAIN_TWICE_THAT_MUCH_LIFE;
use cantrip_mechanics::{cost_reduction, effects};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    cost_changes: &[cost_reduction::colored_spells_you_cast_cost_one_less::<{ cost_reduction::color(Color::White) }>],
    replacements: &[GAIN_TWICE_THAT_MUCH_LIFE],
    abilities: &[ability(
        cost("{4}{W}{W}, {T}"),
        effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Flying, Keyword::Lifelink]).0 }>,
        "{4}{W}{W}, {T}: Creatures you control gain flying and lifelink until end of turn.",
    )],
    ..oracle::THE_WIND_CRYSTAL
};
