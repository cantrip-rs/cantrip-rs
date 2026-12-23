use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ATTACKS, effects::exile_first_target, "Whenever this creature attacks, exile target card from defending player's graveyard.")
        .targets(&[targets::CARD_IN_DEFENDING_PLAYERS_GRAVEYARD])],
    ..oracle::GRAVEN_ABOMINATION
};
