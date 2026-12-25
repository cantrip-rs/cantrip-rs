use cantrip_api::*;
use cantrip_mechanics::statics::have_trample;
use cantrip_mechanics::{library, targets, triggers};
use cantrip_oracle as oracle;

/// "that player exiles the top card of their library. Until end of turn, that creature's controller may play that card and they may
/// spend mana as though it were mana of any color to cast that spell." (CR 406.3, 305.1, 601.3, 609.4b): the enchanted player (the
/// trigger's data, so the Aura may have left) exiles their top card; the damaging creature's controller may play it this turn, a land
/// under the ordinary land-play rules, and spend mana of any color to cast it.
fn that_player_exiles_a_card_its_controller_may_play(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    let enchanted = PlayerId(item.data[0] as u8);
    let controller = g.controller(creature);
    let grant = PlayGrant { lands: true, any_color: true, expiry: Expiry::EndOfTurn, ..PlayGrant::CAST };
    library::exile_top_may_play(g, enchanted, 1, controller, grant);
    Ok(())
}

/// "Creatures attacking enchanted player" (CR 508.1b, 506.4): for as long as each is an attacking creature, and not those attacking a
/// planeswalker that player controls.
fn creatures_attacking_enchanted_player(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let state = q.state();
    so_far.is(CardType::Creature)
        && state.obj(source).attached_player.is_some_and(|p| state.attackers.iter().any(|a| a.id == affected && a.target == Target::Player(p)))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_DEALS_COMBAT_DAMAGE_TO_ENCHANTED_PLAYER,
        that_player_exiles_a_card_its_controller_may_play,
        "Whenever a creature deals combat damage to enchanted player, that player exiles the top card of their library. Until end of turn, that creature's controller may play that card and they may spend mana as though it were mana of any color to cast that spell.",
    )],
    enchant: Some(targets::PLAYER),
    statics: &[static_ability(Layer::Ability, creatures_attacking_enchanted_player, have_trample, "Creatures attacking enchanted player have trample.")],
    ..oracle::CURSE_OF_HOSPITALITY
};
