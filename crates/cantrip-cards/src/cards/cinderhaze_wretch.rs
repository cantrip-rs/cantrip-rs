use cantrip_api::*;
use cantrip_mechanics::{effects, targets, your_turn};
use cantrip_oracle as oracle;

/// "{T}: Target player discards a card. Activate only during your turn." (CR 701.9a, 602.5b): the limit is only the turn, so it may be
/// activated in your combat as well as your main phases. "Put a -1/-1 counter on this creature: Untap this creature." (CR 118.3):
/// the counter is a cost, so a Wretch whose toughness it brings to 0 dies (CR 704.5f) before the untap resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::target_player_discards::<1>, "{T}: Target player discards a card. Activate only during your turn.")
            .targets(&[targets::PLAYER])
            .condition(your_turn),
        ability(
            put_counters(CounterKind::MinusOne, 1),
            effects::untap_self,
            "Put a -1/-1 counter on this creature: Untap this creature.",
        ),
    ],
    ..oracle::CINDERHAZE_WRETCH
};
