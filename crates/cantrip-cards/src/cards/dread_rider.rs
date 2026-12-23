use cantrip_api::*;
use cantrip_mechanics::targets::filters;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "{1}{B}, {T}, Exile a creature card from your graveyard: Target opponent loses 3 life." (CR 119.3): the exiled creature card is
    // part of the cost (CR 602.2b), so it can't be activated without one in the graveyard.
    abilities: &[ability(
        cost("{1}{B}, {T}").and(exile_from_graveyard_of(1, filters::creature)),
        effects::target_player_loses_life::<3>,
        "{1}{B}, {T}, Exile a creature card from your graveyard: Target opponent loses 3 life.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::DREAD_RIDER
};
