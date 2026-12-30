use cantrip_api::*;
use cantrip_mechanics::{library, statics, triggers};
use cantrip_oracle as oracle;

/// "Exile the top card of your library. This creature gets +X/+0 until end of turn, where X is that card's mana value. You may
/// play that card this turn." (CR 514.2, 305.1, 601.3, 202.3): "your" is the creature's controller, and a creature that has
/// left still exiles. An empty library exiles nothing.
fn exile_and_grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(&card) = library::exile_top_play_this_turn(g, item.controller, 1).first() else { return Ok(()) };
    let x = g.mana_value(card) as i32;
    if g.is_on_battlefield(item.object) {
        g.add_effect(item.object, item.object, EffectKind::Pump(x, 0), Duration::EndOfTurn);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    delayed: &[triggered(
        triggers::YOUR_UPKEEP,
        exile_and_grow,
        "At the beginning of your upkeep, exile the top card of your library. This creature gets +X/+0 until end of turn, where X is that card's mana value. You may play that card this turn.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        statics::commander_creatures_you_own,
        statics::grant_delayed_ability,
        "Commander creatures you own have \"At the beginning of your upkeep, exile the top card of your library. This creature gets +X/+0 until end of turn, where X is that card's mana value. You may play that card this turn.\"",
    )],
    ..oracle::TAVERN_BRAWLER
};
