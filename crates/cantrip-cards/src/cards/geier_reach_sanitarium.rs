use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{2}, {T}"),
            effects::each_player_draws_then_discards_a_card,
            "{2}, {T}: Each player draws a card, then discards a card.",
        ),
    ],
    ..oracle::GEIER_REACH_SANITARIUM
};
