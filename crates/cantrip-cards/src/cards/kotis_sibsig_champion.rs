use cantrip_api::*;
use cantrip_mechanics::{cast_from_your_graveyard, effects, history, triggers};
use cantrip_oracle as oracle;

const PERMISSION: &str =
    "Once during each of your turns, you may cast a creature spell from your graveyard by exiling three other cards from your graveyard in addition to paying its other costs.";

/// "Once during each of your turns, you may cast a creature spell from your graveyard" (CR 601.3): the permission is this
/// object's own, used once a turn.
fn cast_a_creature_spell_once(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> Option<Cost> {
    if q.state().turn.active != player || history::permission_used_this_turn(q, asker) {
        return None;
    }
    cast_from_your_graveyard::card_of_type::<{ CardType::Creature as u8 }>(q, asker, card, player)
}

pub static CARD: CardDef = CardDef {
    granted_ways: &[GrantedWay {
        text: PERMISSION,
        cost: cast_a_creature_spell_once,
        permission: true,
        // "By exiling three other cards from your graveyard in addition to paying its other costs" (CR 601.2f, 118.8).
        additional: exile_from_graveyard(3),
        ..GrantedWay::CAST
    }],
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::creature_you_control_enters_from_or_cast_from_a_graveyard),
        effects::two_plus_one_counters_on_this,
        "Whenever one or more creatures you control enter, if one or more of them entered from a graveyard or was cast from a graveyard, put two +1/+1 counters on Kotis.",
    )
    .once_per_batch()],
    ..oracle::KOTIS_SIBSIG_CHAMPION
};
