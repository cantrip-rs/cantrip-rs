use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "This Vehicle can't be blocked except by Vehicles." (CR 509.1b): only a Vehicle, read through the source's own text (CR
/// 612), may block it.
fn cant_be_blocked_except_by_vehicles(q: &dyn Query, source: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    source != attacker || q.chars(blocker).has_subtype(q.words(source).subtype(Subtype::Vehicle))
}

pub static CARD: CardDef = CardDef {
    block_rules: &[cant_be_blocked_except_by_vehicles],
    abilities: &[
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            effects::may_cast_first_target_free_exiling_it,
            "Whenever this Vehicle deals combat damage to a player, you may cast target instant or sorcery card from that player's graveyard without paying its mana cost. If that spell would be put into a graveyard, exile it instead.",
        )
        .targets(&[target(targets::instant_or_sorcery_card_in_that_players_graveyard)]),
        crew(2, "Crew 2"),
    ],
    ..oracle::DELUXE_DRAGSTER
};
