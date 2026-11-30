use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets::filters;
use cantrip_oracle as oracle;

/// High Market: "{T}: Add {C}." and "{T}, Sacrifice a creature: You gain 1 life." The second is not a mana ability (CR 605.1a):
/// it uses the stack, its creature sacrificed as the cost is paid (CR 602.2b, 601.2h) and the life gained as it resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(TAP.and(sacrifice(1, filters::creature)), effects::gain_life_amount::<1>, "{T}, Sacrifice a creature: You gain 1 life."),
    ],
    ..oracle::HIGH_MARKET
};
