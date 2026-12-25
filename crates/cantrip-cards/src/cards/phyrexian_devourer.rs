use cantrip_api::*;
use cantrip_mechanics::{effects, library};
use cantrip_oracle as oracle;

/// "When this creature's power is 7 or greater, sacrifice it" (CR 603.8): the state trigger's condition. Its power is read through the
/// layers, counters included.
fn power_is_seven_or_more(q: &dyn Query, asker: &Asker) -> bool {
    q.chars(asker.source).power.is_some_and(|power| power >= 7)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        state_triggered(power_is_seven_or_more, effects::sacrifice_self, "When this creature's power is 7 or greater, sacrifice it."),
        ability(
            library::exile_top_cost(1),
            effects::exiled_cards_mana_value_counters_on_self::<{ CounterKind::PlusOne as usize }>,
            "Exile the top card of your library: Put X +1/+1 counters on this creature, where X is the exiled card's mana value.",
        ),
    ],
    ..oracle::PHYREXIAN_DEVOURER
};
