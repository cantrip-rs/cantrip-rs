use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{1}{R}, Sacrifice this enchantment: Add {R}{R}{R}{R}." (CR 605.1a): it targets nothing and is not a loyalty ability, so it is a mana ability.
pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        cost("{1}{R}").and(SACRIFICE_THIS),
        add_n(Mana::R, 4),
        "{1}{R}, Sacrifice this enchantment: Add {R}{R}{R}{R}.",
    )],
    ..oracle::VESSEL_OF_VOLATILITY
};
