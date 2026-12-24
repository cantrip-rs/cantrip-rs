use cantrip_api::*;
use cantrip_mechanics::{library, triggers};
use cantrip_oracle as oracle;

/// "Spells you cast but don't own cost {1} less to cast" (CR 601.2f, 118.7a): its controller's spells whose owner is another
/// player; a generic reduction takes only the generic part. Lands are never cast, so they are never asked.
fn spells_you_cast_but_dont_own_cost_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let Costed::Spell(spell) = costed else { return CostDelta::NONE };
    if player == q.controller(source) && q.obj(spell).owner != player { CostDelta::less(1) } else { CostDelta::NONE }
}

/// "Look at the top card of that player's library, then exile it face down. You may play that card for as long as it remains
/// exiled, and mana of any type can be spent to cast that spell" (CR 406.3, 400.7, 609.4b): the ability's controller looks at it
/// and may play it, lands included; the permission lasts while it stays exiled.
fn look_at_top_card_exile_it_face_down_you_may_play_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(whose) = item.subject else { return Ok(()) };
    let grant = PlayGrant { lands: true, any_type: true, ..PlayGrant::CAST };
    library::exile_top_face_down_may_look_and_play(g, whose, 1, item.controller, grant);
    Ok(())
}

/// "Whenever one or more creatures you control deal combat damage to a player" (CR 510.2, 603.2c): the damage those creatures
/// deal to each player is one event to the trigger, one trigger for each player damaged (`sums_per_subject`), with "that player"
/// fixed as its subject. The shared trigger skips a creature that deals no damage and damage to a planeswalker or a creature.
pub static CARD: CardDef = CardDef {
    cost_changes: &[spells_you_cast_but_dont_own_cost_less],
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::creature_you_control_deals_combat_damage_to_player),
        look_at_top_card_exile_it_face_down_you_may_play_it,
        "Whenever one or more creatures you control deal combat damage to a player, look at the top card of that player's library, then exile it face down. You may play that card for as long as it remains exiled, and mana of any type can be spent to cast that spell.",
    )
    .sums_per_subject()],
    ..oracle::GONTI_CANNY_ACQUISITOR
};
