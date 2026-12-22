use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::DAMAGE, triggers::deals_combat_damage_to_player),
        effects::return_this_to_hand,
        "When this creature deals combat damage to a player, return it to its owner's hand.",
    )],
    ..oracle::PERSISTENT_NIGHTMARE
};

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], effects::target_player_mills::<13>),
    abilities: &[ability(
        cost("{3}{U}{U}"),
        effects::put_this_card_onto_battlefield_transformed,
        "{3}{U}{U}: Put this card from your graveyard onto the battlefield transformed. Activate only as a sorcery.",
    )
    .from(ZoneKind::Graveyard)
    .sorcery_speed()],
    back: Some(&BACK),
    ..oracle::STARTLED_AWAKE
};
