use cantrip_api::*;
use cantrip_mechanics::effects::this_gains_first_strike;
use cantrip_mechanics::delayed;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{W}").and(exile_from_graveyard(3)), this_gains_first_strike, "{W}, Exile three cards from your graveyard: This creature gains first strike until end of turn."),
        ability(discard_cards(1), delayed::exile_this_then_return_at_next_end_step_0, "Discard a card: Exile this creature. Return it to the battlefield under its owner's control at the beginning of the next end step."),
    ],
    delayed: &[delayed_trigger(delayed::return_exiled_to_battlefield, "Return it to the battlefield under its owner's control.")],
    ..oracle::FLEETING_SPIRIT
};
