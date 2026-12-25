use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Whenever enchanted player casts a spell" (CR 603.2, 601.2i): a spell cast by the player this Aura enchants.
fn enchanted_player_casts_a_spell(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let enchanted = q.obj(source).attached_player?;
    match event {
        Event::SpellCast { player, .. } if *player == enchanted => Fired::PLAIN,
        _ => None,
    }
}

/// "When enchanted player loses the game" (CR 104.3, 603.2): the game-lost event for the player this Aura enchants.
fn enchanted_player_loses_the_game(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let enchanted = q.obj(source).attached_player?;
    match event {
        Event::GameLost { player, .. } if *player == enchanted => Fired::PLAIN,
        _ => None,
    }
}

const ENCHANTED_PLAYER_CASTS_A_SPELL: Trigger = when(EventMask::SPELL_CAST, enchanted_player_casts_a_spell);
const ENCHANTED_PLAYER_LOSES_THE_GAME: Trigger = when(EventMask::GAME_OVER, enchanted_player_loses_the_game);

/// "Put a spite counter on this Aura" (CR 122.1): one spite counter for each spell the enchanted player casts.
fn put_a_spite_counter_on_this_aura(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::Spite, 1);
    Ok(())
}

/// "You gain X life and draw X cards, where X is the number of spite counters on this Aura" (CR 119.3, 121.1, 608.2h): X is the
/// count on this Aura as the ability resolves, read from the object, which keeps its counters after it leaves the battlefield.
fn gain_life_and_draw_per_spite_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.obj(item.object).counters(CounterKind::Spite);
    effects::gain_life(g, item, x)?;
    g.draw(item.controller, x as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            ENCHANTED_PLAYER_CASTS_A_SPELL,
            put_a_spite_counter_on_this_aura,
            "Whenever enchanted player casts a spell, put a spite counter on this Aura.",
        ),
        triggered(
            ENCHANTED_PLAYER_LOSES_THE_GAME,
            gain_life_and_draw_per_spite_counter,
            "When enchanted player loses the game, you gain X life and draw X cards, where X is the number of spite counters on this Aura.",
        ),
    ],
    enchant: Some(targets::PLAYER),
    ..oracle::CURSE_OF_VENGEANCE
};
