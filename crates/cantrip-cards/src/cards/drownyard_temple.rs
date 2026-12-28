use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        // It functions only in the graveyard (CR 113.6m); the returned card is a new object (CR 400.7).
        ability(cost("{3}"), effects::return_this_card_to_battlefield_tapped, "{3}: Return this card from your graveyard to the battlefield tapped.")
            .from(ZoneKind::Graveyard),
    ],
    ..oracle::DROWNYARD_TEMPLE
};
