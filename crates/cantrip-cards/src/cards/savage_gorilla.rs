use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets -3/-3 until end of turn." (CR 613.4c), then "Draw a card." (CR 121.1). The cost sacrifices this creature (CR 602.2,
/// 701.21a). Nothing happens, and nothing is drawn, when the target is no longer legal (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{U}{B}").and(TAP).and(SACRIFICE_THIS),
        effects::target_creature_gets_then_draw_a_card::<-3, -3>,
        "{U}{B}, {T}, Sacrifice this creature: Target creature gets -3/-3 until end of turn. Draw a card.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::SAVAGE_GORILLA
};
