use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets};
use cantrip_oracle as oracle;

/// "Choose one" (CR 700.2): the mode and its target are chosen as the spell is cast.
static MODAL: ModalDef = modes(&[
    mode(
        |g, item| library::look_at_top_take_one_rest_to_graveyard(g, item.controller, item.object, 5),
        "Look at the top five cards of your library. Put one of those cards into your hand and the rest into your graveyard.",
    ),
    mode(effects::each_opponent_loses_life_you_gain_life::<3>, "Each opponent loses 3 life and you gain 3 life."),
    mode(effects::damage_first_target::<5>, "Maestros Charm deals 5 damage to target creature or planeswalker.")
        .targets(&[targets::CREATURE_OR_PLANESWALKER]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::MAESTROS_CHARM };
