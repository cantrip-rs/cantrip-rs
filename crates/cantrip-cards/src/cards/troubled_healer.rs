use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_mechanics::targets::{self, filters::land};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(sacrifice(1, land), prevention::prevent_the_next_damage_to_first_target::<2>, "Sacrifice a land: Prevent the next 2 damage that would be dealt to any target this turn.").targets(&[targets::ANY])],
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent the next 2 damage that would be dealt to any target this turn.")],
    ..oracle::TROUBLED_HEALER
};
