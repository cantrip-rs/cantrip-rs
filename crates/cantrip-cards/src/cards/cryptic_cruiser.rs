use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, processors, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[ability(
        cost("{2}{U}").and(part(&processors::PUT_OPPONENT_EXILED_CARD_INTO_GRAVEYARD, 1)),
        effects::tap_targets,
        "{2}{U}, Put a card an opponent owns from exile into that player's graveyard: Tap target creature.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::CRYPTIC_CRUISER
};
