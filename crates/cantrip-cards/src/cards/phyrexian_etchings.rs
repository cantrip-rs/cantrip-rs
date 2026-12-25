use cantrip_api::*;
use cantrip_mechanics::{cumulative_upkeep, cumulative_upkeep::Payment, effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        cumulative_upkeep!(
            Payment::Mana(mana("{B}")),
            "Cumulative upkeep {B} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)"
        ),
        triggered(triggers::YOUR_END_STEP, effects::draw_for_each_counter_on_this::<{ CounterKind::Age as usize }>, "At the beginning of your end step, draw a card for each age counter on this enchantment."),
        triggered(
            triggers::THIS_DIES,
            effects::lose_life_for_each_counter_on_this::<{ CounterKind::Age as usize }, 2>,
            "When this enchantment is put into a graveyard from the battlefield, you lose 2 life for each age counter on it.",
        ),
    ],
    ..oracle::PHYREXIAN_ETCHINGS
};
