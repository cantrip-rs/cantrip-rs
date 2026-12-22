use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Sacrifice a land: You gain 3 life." Not a mana ability: it uses the stack.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(Cost::sacrifice(1, cantrip_mechanics::targets::filters::land), |g, item| cantrip_mechanics::effects::gain_life(g, item, 3), "Sacrifice a land: You gain 3 life.")],
    ..oracle::OVERGROWN_ESTATE
};
