use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{T}").and(EXERT),
        tokens::create_a_vigilant_warrior,
        "{T}, Exert this creature: Create a 1/1 white Warrior creature token with vigilance. (An exerted creature won't untap during your next untap step.)",
    )],
    ..oracle::STEWARD_OF_SOLIDARITY
};

pub static EXTRA: &[&CardDef] = &[&tokens::WARRIOR_1_1_WHITE];
