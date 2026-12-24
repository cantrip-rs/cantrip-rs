use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever an artifact creature you control deals combat damage to a player" (CR 510.2, 603.2): the creature_you_control matcher,
/// for a creature that is an artifact as it dealt the damage (CR 608.2h), one trigger for each such creature and player.
fn artifact_creature_you_control_deals_combat_damage_to_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Damage { source: from, .. } = event else { return None };
    if !q.chars(*from).is(CardType::Artifact) {
        return None;
    }
    triggers::creature_you_control_deals_combat_damage_to_player(q, me, event)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, artifact_creature_you_control_deals_combat_damage_to_player),
        |g, item| effects::draw(g, item, 1),
        "Whenever an artifact creature you control deals combat damage to a player, draw a card.",
    )],
    ..oracle::RESEARCH_THIEF
};
