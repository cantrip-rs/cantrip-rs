use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "{1}{B}, Sacrifice this creature: You draw two cards and you lose 2 life." The sacrifice is part of the cost (CR 118.1, 602.2b),
    // so the creature is gone before the draw happens; the life is lost even when the library is empty, since the draw does nothing and the next instruction still happens (CR 608.2c).
    abilities: &[ability(
        cost("{1}{B}").and(SACRIFICE_THIS),
        effects::draw_two_cards_and_lose_2_life,
        "{1}{B}, Sacrifice this creature: You draw two cards and you lose 2 life.",
    )],
    ..oracle::MORIOK_REPLICA
};
