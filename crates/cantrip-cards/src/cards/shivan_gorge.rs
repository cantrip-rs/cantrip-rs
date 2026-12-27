use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{T}: Add {C}." and "{2}{R}, {T}: Shivan Gorge deals 1 damage to each opponent." (CR 605.1a, 120.3): the source is the
/// land, so the damage has no color.
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{2}{R}").and(TAP),
            effects::damage_each_opponent_n::<1>,
            "{2}{R}, {T}: Shivan Gorge deals 1 damage to each opponent.",
        ),
    ],
    ..oracle::SHIVAN_GORGE
};
