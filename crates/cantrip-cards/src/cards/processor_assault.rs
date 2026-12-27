use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, processors, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    spell: spell(&[targets::CREATURE], effects::damage_first_target::<5>),
    // As an additional cost to cast this spell, put a card an opponent owns from exile into that player's graveyard (CR 118.8, 601.2h).
    additional_cost: Some(part(&processors::PUT_OPPONENT_EXILED_CARD_INTO_GRAVEYARD, 1)),
    ..oracle::PROCESSOR_ASSAULT
};
