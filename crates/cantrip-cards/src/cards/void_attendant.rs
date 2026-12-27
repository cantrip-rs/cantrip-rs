use cantrip_api::*;
use cantrip_mechanics::{devoid, processors, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[ability(
        cost("{1}{G}").and(part(&processors::PUT_OPPONENT_EXILED_CARD_INTO_GRAVEYARD, 1)),
        tokens::create_eldrazi_scions::<1>,
        "{1}{G}, Put a card an opponent owns from exile into that player's graveyard: Create a 1/1 colorless Eldrazi Scion creature token. It has \"Sacrifice this token: Add {C}.\"",
    )],
    ..oracle::VOID_ATTENDANT
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SCION];
