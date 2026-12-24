use cantrip_api::*;
use cantrip_mechanics::{combat, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::put_first_target_on_top_of_library, "{T}: Put target creature card from your graveyard on top of your library. Activate only during your turn, before attackers are declared.")
            .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD])
            .condition(combat::during_your_turn_before_attackers),
    ],
    ..oracle::HUA_TUO_HONORED_PHYSICIAN
};
