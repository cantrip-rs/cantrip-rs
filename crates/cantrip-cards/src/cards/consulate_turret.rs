use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "{T}: You get {E} (an energy counter)." (CR 107.14). It is not a mana ability, so it goes on the stack.
/// "{T}, Pay {E}{E}{E}: This artifact deals 2 damage to target player or planeswalker." (CR 602.2, 107.14, 120.3).
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::you_get_energy::<1>, "{T}: You get {E} (an energy counter)."),
        ability(
            TAP.and(Cost::pay_energy(3)),
            effects::damage_first_target::<2>,
            "{T}, Pay {E}{E}{E}: This artifact deals 2 damage to target player or planeswalker.",
        )
        .targets(&[targets::PLAYER_OR_PLANESWALKER]),
    ],
    ..oracle::CONSULATE_TURRET
};
