use cantrip_api::*;
use cantrip_mechanics::your_creatures_have_total_power_at_least;
use cantrip_oracle as oracle;

/// Formidable's "Activate only if" is checked as the ability is activated (CR 602.5): creatures you control have total power 8 or
/// greater, asked when the mana ability is activated.
pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        TAP,
        add_n(Mana::C, 3),
        "Formidable \u{2014} {T}: Add {C}{C}{C}. Activate only if creatures you control have total power 8 or greater.",
    )
    .condition(your_creatures_have_total_power_at_least::<8>)],
    ..oracle::CIRCLE_OF_ELDERS
};
