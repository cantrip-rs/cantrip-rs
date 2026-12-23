use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target planeswalker that player controls or battle that player protects", the player the damage was dealt to being the
/// event's subject (CR 603.3d). A battle is protected by the player it is defended by, which is its controller when no
/// protector was chosen (`defending_player_of`).
fn planeswalker_or_battle_that_player_protects(q: &dyn Query, _: &Asker, t: Target) -> bool {
    let Target::Object(id) = t else { return false };
    if q.chars(id).is(CardType::Planeswalker) {
        return targets::controlled_by_that_player(q, id);
    }
    matches!(q.event_subject(), Target::Player(p) if q.chars(id).is(CardType::Battle) && defending_player_of(q.state(), t) == Some(p))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}{R}"), effects::this_gets::<2, 0>, "{2}{R}: This creature gets +2/+0 until end of turn."),
        triggered(
            when(EventMask::DAMAGE, triggers::deals_combat_damage_to_an_opponent),
            effects::this_deals_that_much_damage_to_target,
            "Whenever this creature deals combat damage to an opponent, it deals that much damage to target planeswalker that player controls or battle that player protects.",
        )
        .damage_amount()
        .targets(&[target(planeswalker_or_battle_that_player_protects)]),
    ],
    ..oracle::RAMPAGING_RAPTOR
};
