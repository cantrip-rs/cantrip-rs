use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{4}{B}").and(Cost::sacrifice(1, targets::filters::creature)),
            effects::return_first_target_to_hand,
            "{4}{B}, Sacrifice a creature: Return target creature card from your graveyard to your hand.",
        )
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD]),
        ability(
            cost("{4}{G}"),
            effects::plus_one_counters_on_target::<1>,
            "{4}{G}: Put a +1/+1 counter on target creature.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::GOLGARI_GUILDMAGE
};
