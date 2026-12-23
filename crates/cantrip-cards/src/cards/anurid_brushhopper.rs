use cantrip_api::*;
use cantrip_mechanics::delayed;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        discard_cards(2),
        delayed::exile_this_then_return_at_next_end_step_0,
        "Discard two cards: Exile this creature. Return it to the battlefield under its owner's control at the beginning of the next end step.",
    )],
    delayed: &[delayed_trigger(delayed::return_exiled_to_battlefield, "Return it to the battlefield under its owner's control.")],
    ..oracle::ANURID_BRUSHHOPPER
};
