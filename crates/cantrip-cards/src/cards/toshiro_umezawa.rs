use cantrip_api::*;
use cantrip_mechanics::{bushido, effects, targets, triggers};
use cantrip_oracle as oracle;

fn instant_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Instant])
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        bushido::trigger::<1>("Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)"),
        triggered(triggers::CREATURE_AN_OPPONENT_CONTROLS_DIES, effects::may_cast_first_target_exiling_it_paying_costs,
            "Whenever a creature an opponent controls dies, you may cast target instant card from your graveyard. If that spell would be put into a graveyard, exile it instead.")
            .targets(&[target(instant_card_in_your_graveyard)]),
    ],
    ..oracle::TOSHIRO_UMEZAWA
};
