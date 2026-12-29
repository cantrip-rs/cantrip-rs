use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::{cast_from_your_graveyard, effects, triggers};
use cantrip_oracle as oracle;

/// "As long as you control three or more tapped Pirates and/or Vehicles" (CR 113.6e, 205.3m, 301.7): a count of the permanents
/// the asker's player controls, read as the cast is proposed; a Pirate or Vehicle that is tapped counts whatever its other types.
/// "Pirate" is read through the words of this card's text (CR 612).
fn three_or_more_tapped_pirates_and_vehicles(q: &dyn Query, asker: &Asker) -> bool {
    let pirate = q.words(asker.source).subtype(Subtype::Pirate);
    q.permanents_of(asker.controller)
        .into_iter()
        .filter(|&id| {
            let chars = q.chars(id);
            q.obj(id).tapped && (chars.has_subtype(pirate) || chars.has_subtype(Subtype::Vehicle))
        })
        .count()
        >= 3
}

/// "You may cast this card from your graveyard as long as you control three or more tapped Pirates and/or Vehicles" (CR 601.3,
/// 113.6e): this card, by its owner, while the count above holds.
fn while_three_tapped_pirates_and_vehicles(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> bool {
    cast_from_your_graveyard::this_card_by_its_owner(q, asker, card, player) && three_or_more_tapped_pirates_and_vehicles(q, asker)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "Whenever a creature you control deals combat damage to a player, draw a card." (CR 510.2, 603.2): Yathan Tombguard's
        // shape, with the creature's own combat damage as the event.
        triggered(
            when_asked(EventMask::DAMAGE, triggers::creature_you_control_deals_combat_damage_to_player),
            effects::draw_a_card,
            "Whenever a creature you control deals combat damage to a player, draw a card.",
        ),
        crew(3, "Crew 3"),
    ],
    exile_casts: &[ExileCast { allows: while_three_tapped_pirates_and_vehicles, ..cast_from_your_graveyard::PERMISSION }],
    ..oracle::THE_INDOMITABLE
};
