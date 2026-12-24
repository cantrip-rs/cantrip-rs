use cantrip_api::*;
use cantrip_mechanics::{encore, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_DIES, tokens::create_a_treasure, "When this creature dies, create a Treasure token."),
        encore::ability(
            mana("{3}{R}"),
            "Encore {3}{R} ({3}{R}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)",
        ),
    ],
    delayed: &[encore::SACRIFICE],
    ..oracle::IMPULSIVE_PILFERER
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
