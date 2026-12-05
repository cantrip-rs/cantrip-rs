use cantrip_api::*;
use cantrip_mechanics::triggers::{annihilator, CAST_THIS_SPELL};
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            CAST_THIS_SPELL,
            effects::may_return_first_target_to_battlefield,
            "When you cast this spell, you may return target creature card from your graveyard to the battlefield.",
        )
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD]),
        annihilator::<2>("Annihilator 2 (Whenever this creature attacks, defending player sacrifices two permanents of their choice.)"),
    ],
    ..oracle::ARTISAN_OF_KOZILEK
};
