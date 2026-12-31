use cantrip_api::*;
use cantrip_mechanics::{effects, graveyards, history, statics::itself, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// "Coram gets +X/+0, where X is the greatest power among creature cards in all graveyards." (CR 613.4c, 208.1): the creature cards
/// in every player's graveyard as they are now; a negative greatest power counts as 0 (CR 107.1b).
fn plus_greatest_power_among_creature_cards_in_all_graveyards(q: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    let greatest = graveyards::creature_cards_in_graveyards_in_layers(q).filter_map(|id| q.chars(id).power).max().unwrap_or(0).max(0);
    chars.power = chars.power.map(|v| v + greatest);
}

/// "During each of your turns, you may play a land and cast a spell from among cards in graveyards that were put there from
/// libraries this turn." (CR 601.3, 305.1): a way for the land (`LAND`) and one for the spell, each used up by the one play or cast
/// made by it this turn, for a card in any player's graveyard that came there from its owner's library (CR 404.2) this turn. The
/// land play uses the land drop (CR 305.2); the spell is cast for its costs.
fn way<const LAND: bool>(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> Option<Cost> {
    let c = q.chars(card);
    if player != asker.controller
        || q.state().turn.active != player
        || c.is(CardType::Land) != LAND
        || !history::put_into_graveyard_from_library_this_turn(q, q.obj(card).owner).contains(&card)
        || history::permission_used_this_turn(q, asker)
    {
        return None;
    }
    Some(if LAND { Cost::NONE } else { Cost::mana(q.card(c.card).cost) })
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        itself,
        plus_greatest_power_among_creature_cards_in_all_graveyards,
        "Coram gets +X/+0, where X is the greatest power among creature cards in all graveyards.",
    )],
    abilities: &[triggered(THIS_ATTACKS, effects::each_player_mills::<1>, "Whenever Coram attacks, each player mills a card.")],
    granted_ways: &[
        GrantedWay {
            text: "During each of your turns, you may play a land from among cards in graveyards that were put there from libraries this turn.",
            cost: way::<true>,
            lands: true,
            permission: true,
            any_graveyard: true,
            ..GrantedWay::CAST
        },
        GrantedWay {
            text: "During each of your turns, you may cast a spell from among cards in graveyards that were put there from libraries this turn.",
            cost: way::<false>,
            permission: true,
            any_graveyard: true,
            ..GrantedWay::CAST
        },
    ],
    ..oracle::CORAM_THE_UNDERTAKER
};
