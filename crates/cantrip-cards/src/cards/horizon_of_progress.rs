use cantrip_api::*;
use cantrip_mechanics::{effects, lands, mana};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(
            TAP.and(life(1)),
            add_by(mana::add_one_mana_of_any_type_a_land_you_control_could_produce),
            "{T}, Pay 1 life: Add one mana of any type that a land you control could produce.",
        ),
        // "You may put a land card from your hand onto the battlefield tapped" (CR 305.4: put, not played).
        ability(cost("{3}, {T}"), effects::may_put_a_land_from_hand_tapped, "{3}, {T}: You may put a land card from your hand onto the battlefield tapped."),
        lands::sacrifice_to_draw(cost("{1}, {T}"), "{1}, {T}, Sacrifice this land: Draw a card."),
    ],
    ..oracle::HORIZON_OF_PROGRESS
};
