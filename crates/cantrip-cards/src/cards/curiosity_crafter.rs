use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature token you control deals combat damage to a player" (CR 510.2, 111.1): the creature_you_control matcher,
/// for a token as it dealt the damage (the token's own object, read as it is, CR 608.2h).
fn creature_token_you_control_deals_combat_damage_to_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Damage { source: from, .. } = event else { return None };
    if !q.obj(*from).token {
        return None;
    }
    triggers::creature_you_control_deals_combat_damage_to_player(q, me, event)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, creature_token_you_control_deals_combat_damage_to_player),
        |g, item| effects::draw(g, item, 1),
        "Whenever a creature token you control deals combat damage to a player, draw a card.",
    )],
    play_rules: &[PlayRule::MaximumHandSize(None)],
    ..oracle::CURIOSITY_CRAFTER
};
