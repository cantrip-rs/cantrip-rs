use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever one or more non-Human creatures you control deal combat damage to a player" (CR 510.2, 603.2c): not a Human as
/// the layers make it when it deals the damage.
fn non_human_creature_deals_combat_damage_to_a_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let human = q.words(me.source).subtype(Subtype::Human);
    match event {
        Event::Damage { source, .. } if !q.chars(*source).has_subtype(human) => triggers::creature_you_control_deals_combat_damage_to_player(q, me, event),
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, non_human_creature_deals_combat_damage_to_a_player),
        |g, item| effects::draw(g, item, 1),
        "Whenever one or more non-Human creatures you control deal combat damage to a player, draw a card.",
    )
    .sums_per_subject()],
    ..oracle::KEEPER_OF_FABLES
};
