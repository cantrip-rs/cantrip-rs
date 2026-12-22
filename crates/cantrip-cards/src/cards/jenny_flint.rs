use cantrip_api::*;
use cantrip_mechanics::{effects, lands, partner_with, targets, training, triggers};
use cantrip_oracle as oracle;

/// "Whenever you sacrifice a Clue or Food" (CR 603.2, 701.21a): a permanent of yours that was a Clue, a Food or both triggers it once.
fn you_sacrifice_a_clue_or_food(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::you_sacrifice_a_subtype::<{ lands::sub(Subtype::Clue) }>(q, me, event)
        .or_else(|| triggers::you_sacrifice_a_subtype::<{ lands::sub(Subtype::Food) }>(q, me, event))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!(
            "Madame Vastra",
            "Partner with Madame Vastra"
        ),
        training::TRIGGER,
        triggered(
            when_asked(EventMask::ZONE_CHANGE, you_sacrifice_a_clue_or_food),
            effects::plus_one_counter_on_target,
            "Whenever you sacrifice a Clue or Food, put a +1/+1 counter on another target creature you control.",
        )
        .targets(&[targets::OTHER_CREATURE_YOU_CONTROL]),
    ],
    ..oracle::JENNY_FLINT
};
