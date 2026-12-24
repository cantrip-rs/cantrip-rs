use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_CAST_A_SPELL_YOU_DONT_OWN,
            effects::plus_one_counter_on_each_creature_you_control,
            "Whenever you cast a spell you don't own, put a +1/+1 counter on each creature you control.",
        ),
        ability(
            cost("{2}").and(sacrifice(1, targets::filters::another_creature)),
            effects::exile_first_target_and_may_cast_it_this_turn,
            "{2}, Sacrifice another creature: Exile target instant or sorcery card from an opponent's graveyard. You may cast it this turn, and mana of any type can be spent to cast that spell. If that spell would be put into a graveyard, exile it instead. Activate only as a sorcery.",
        )
        .sorcery_speed()
        .targets(&[targets::INSTANT_OR_SORCERY_CARD_IN_AN_OPPONENTS_GRAVEYARD]),
    ],
    ..oracle::NITA_FORUM_CONCILIATOR
};
