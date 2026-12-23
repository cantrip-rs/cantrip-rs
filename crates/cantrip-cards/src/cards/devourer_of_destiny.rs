use cantrip_api::*;
use cantrip_mechanics::{effects, library, opening_hand, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    opening_reveal: Some(opening_hand::at_your_first_upkeep),
    abilities: &[triggered(
        triggers::CAST_THIS_SPELL,
        effects::exile_first_target,
        "When you cast this spell, exile target permanent that's one or more colors.",
    )
    .targets(&[target(targets::colored_permanent)])],
    delayed: &[delayed_trigger(
        library::look_at_top_put_up_to_back_rest_exiled::<4, 1>,
        "at the beginning of your first upkeep, look at the top four cards of your library. You may put one of those cards back on top of your library. Exile the rest.",
    )],
    ..oracle::DEVOURER_OF_DESTINY
};
