use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

static MODAL: ModalDef = modes(&[
    mode(effects::first_target_player_draws::<2>, "Target player draws two cards.").targets(&[targets::PLAYER]),
    mode(effects::target_player_discards::<2>, "Target player discards two cards.").targets(&[targets::PLAYER]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::CONSULT_THE_NECROSAGES };
