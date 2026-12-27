use cantrip_api::*;
use cantrip_mechanics::{effects, melee, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature card with mana value X or less from your graveyard", X the number of players you attacked this combat (the
/// count melee uses, `melee::opponents_attacked_this_combat`), read as the target is chosen and again as the ability resolves (CR
/// 608.2b).
fn creature_card_in_your_graveyard_at_most_players_attacked(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let attacked = melee::opponents_attacked_this_combat(q, asker.controller);
    targets::card_in_graveyard(q, t, &[CardType::Creature])
        && matches!(t, Target::Object(id) if q.obj(id).zone == Zone::graveyard(asker.controller)
            && i32::try_from(q.mana_value(id)).is_ok_and(|mana_value| mana_value <= attacked))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        melee::TRIGGER,
        triggered(
            triggers::THIS_ATTACKS,
            effects::return_first_target_to_battlefield,
            "Whenever this creature attacks, return target creature card with mana value X or less from your graveyard to the battlefield, where X is the number of players you attacked this combat.",
        )
        .targets(&[target(creature_card_in_your_graveyard_at_most_players_attacked)]),
    ],
    ..oracle::CUSTODI_SOULCALLER
};
