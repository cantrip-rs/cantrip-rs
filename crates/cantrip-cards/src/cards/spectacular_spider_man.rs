use cantrip_api::*;
use cantrip_mechanics::effects::{self, this_gains_flying};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}"), this_gains_flying, "{1}: Spectacular Spider-Man gains flying until end of turn."),
        ability(
            cost("{1}").and(SACRIFICE_THIS),
            effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Hexproof, Keyword::Indestructible]).0 }>,
            "{1}, Sacrifice Spectacular Spider-Man: Creatures you control gain hexproof and indestructible until end of turn.",
        ),
    ],
    ..oracle::SPECTACULAR_SPIDER_MAN
};
