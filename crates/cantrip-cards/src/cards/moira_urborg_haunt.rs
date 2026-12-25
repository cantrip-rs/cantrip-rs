use cantrip_api::*;
use cantrip_mechanics::{effects, history::put_into_graveyard_from_battlefield_this_turn, targets, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT};
use cantrip_oracle as oracle;

/// "Target creature card in your graveyard that was put there from the battlefield this turn" (CR 115.1, 400.7): a creature card
/// in the asker's own graveyard that went there from the battlefield this turn, the latest move of the object (CR 603.6c). A card
/// milled or discarded was never on the battlefield, so it is not one. Judged as it is chosen and as the ability resolves (CR 608.2b).
fn creature_card_put_there_from_battlefield_this_turn(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Creature])
        && matches!(t, Target::Object(id) if put_into_graveyard_from_battlefield_this_turn(q, asker.controller).contains(&id))
}

const CREATURE_CARD_PUT_THERE_FROM_BATTLEFIELD_THIS_TURN: TargetSpec = target(creature_card_put_there_from_battlefield_this_turn);

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        effects::return_first_target_to_battlefield,
        "Whenever Moira deals combat damage to a player, return to the battlefield target creature card in your graveyard that was put there from the battlefield this turn.",
    )
    .targets(&[CREATURE_CARD_PUT_THERE_FROM_BATTLEFIELD_THIS_TURN])],
    ..oracle::MOIRA_URBORG_HAUNT
};
