use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// Target blue or black creature with flying (CR 115.1): a flying creature that is blue, black, or both.
fn blue_or_black_creature_with_flying(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::creature_of_either_color::<{ Color::Blue as u8 }, { Color::Black as u8 }>().filter)(q, asker, t)
        && (targets::CREATURE_WITH_FLYING.filter)(q, asker, t)
}

/// "Destroy target blue or black creature with flying." (CR 115.1, 701.8).
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(blue_or_black_creature_with_flying)], effects::destroy_first_target),
    ..oracle::WALLOP
};
