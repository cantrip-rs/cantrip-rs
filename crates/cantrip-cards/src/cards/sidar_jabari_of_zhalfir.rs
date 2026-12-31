use cantrip_api::*;
use cantrip_mechanics::{commander, effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "Knight creature card from your graveyard" (CR 115.1, 404.1), the creature type read through this card's words (CR 612.2).
fn knight_creature_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Creature])
        && matches!(t, Target::Object(id) if q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Knight)))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // Once for each attack (CR 603.2c), from the command zone as from the battlefield (CR 113.6b); the intervening "if" is
        // asked again as it resolves (CR 603.4).
        triggered(
            when_asked(EventMask::ATTACKS, triggers::you_attack_with_a_creature_of_subtype::<{ lands::sub(Subtype::Knight) }>)
                .functions_in(ZoneKinds::of(&[ZoneKind::Command, ZoneKind::Battlefield])),
            effects::loot,
            "Eminence \u{2014} Whenever you attack with one or more Knights, if Sidar Jabari is in the command zone or on the battlefield, draw a card, then discard a card.",
        )
        .condition(commander::in_the_command_zone_or_on_the_battlefield)
        .once_per_batch(),
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
            effects::return_first_target_to_battlefield,
            "Whenever Sidar Jabari deals combat damage to a player, return target Knight creature card from your graveyard to the battlefield.",
        )
        .targets(&[target(knight_creature_card_in_your_graveyard)]),
    ],
    ..oracle::SIDAR_JABARI_OF_ZHALFIR
};
