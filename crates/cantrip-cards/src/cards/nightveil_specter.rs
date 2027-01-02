use cantrip_api::*;
use cantrip_mechanics::{top_of_library, triggers};
use cantrip_oracle as oracle;

/// "That player exiles the top card of their library." (CR 406.3): face up, exiled with this object (CR 607.2a), where the
/// permission finds it. An empty library exiles nothing.
fn that_player_exiles_their_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    let top = top_of_library(g, player, 1);
    g.exile_with(&top, g.linked(item), false);
    Ok(())
}

/// "You may play lands and cast spells from among cards exiled with this creature." (CR 607.2a, 601.3): its controller, any card
/// exiled with this object, at the usual timing and for its usual costs (the rulings).
fn allows(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> bool {
    player == asker.controller && q.exiled_with(q.linked_to(asker)).contains(&card)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        that_player_exiles_their_top_card,
        "Whenever this creature deals combat damage to a player, that player exiles the top card of their library.",
    )],
    exile_casts: &[ExileCast {
        text: "You may play lands and cast spells from among cards exiled with this creature.",
        from: ZoneKind::Exile,
        allows,
        additional: Cost::NONE,
        any_type: false,
        any_color: false,
        snow_as_any_color: false,
        lands: true,
        life_for_mana_value: false,
        instead: None,
        spell_replacement: None,
    }],
    ..oracle::NIGHTVEIL_SPECTER
};
