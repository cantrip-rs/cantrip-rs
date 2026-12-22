use cantrip_api::*;
use cantrip_mechanics::{combat, effects, targets, your_turn};
use cantrip_oracle as oracle;

fn your_turn_before_attackers(q: &dyn Query, asker: &Asker) -> bool {
    your_turn(q, asker) && combat::before_attackers_are_declared(q, asker)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::put_first_target_on_top_of_library, "{T}: Put target creature card from your graveyard on top of your library. Activate only during your turn, before attackers are declared.")
            .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD])
            .condition(your_turn_before_attackers),
    ],
    ..oracle::HUA_TUO_HONORED_PHYSICIAN
};
