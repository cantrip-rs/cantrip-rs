use cantrip_api::*;
use cantrip_mechanics::{commander, effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "Target Knight creature card from your graveyard" (CR 115.1, 205.3m): a creature card in your graveyard that is a Knight, the
/// type read through the words of the source's own text (CR 612.2). Sidar Jabari of Zhalfir prints it.
fn knight_creature_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_graveyard(q, t, &[CardType::Creature])
        && matches!(t, Target::Object(id)
            if q.obj(id).zone == Zone::graveyard(asker.controller)
                && q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Knight)))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // Eminence (CR 207.2c, 603.4): the trigger functions in the command zone too (CR 113.6b), and it attacks with one or more
        // Knights (CR 508.1m), so it triggers once per declaration.
        triggered(
            when_asked(EventMask::ATTACKS, triggers::you_attack_with_a_creature_of_subtype::<{ lands::sub(Subtype::Knight) }>)
                .functions_in(ZoneKinds::of(&[ZoneKind::Command, ZoneKind::Battlefield])),
            effects::draw_then_discard::<1, 1>,
            "Eminence — Whenever you attack with one or more Knights, if Sidar Jabari is in the command zone or on the battlefield, draw a card, then discard a card.",
        )
        .condition(commander::in_the_command_zone_or_on_the_battlefield)
        .once_per_batch(),
        // "Return target Knight creature card from your graveyard to the battlefield" (CR 400.7: a target that left is illegal).
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
            effects::return_first_target_to_battlefield,
            "Whenever Sidar Jabari deals combat damage to a player, return target Knight creature card from your graveyard to the battlefield.",
        )
        .targets(&[target(knight_creature_card_in_your_graveyard)]),
    ],
    ..oracle::SIDAR_JABARI_OF_ZHALFIR
};
