use cantrip_api::*;
use cantrip_mechanics::{target_player_sacrifices_a_creature, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{4}{B}").and(TAP).and(SACRIFICE_THIS),
            target_player_sacrifices_a_creature,
            "{4}{B}, {T}, Sacrifice this land: Target opponent sacrifices a creature of their choice.",
        )
        .targets(&[targets::OPPONENT]),
    ],
    ..oracle::BLIGHTED_FEN
};
