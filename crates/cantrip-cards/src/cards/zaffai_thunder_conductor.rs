use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "an opponent chosen at random" (CR 120.3): one of the opponents still in the game, picked by the game at random (`choose_at_random`),
/// takes `n` damage from the source.
fn damage_an_opponent_chosen_at_random(g: &mut dyn Game, item: &StackItem, n: u32) {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    if opponents.is_empty() {
        return;
    }
    let chosen = opponents[g.choose_at_random(opponents.len())];
    g.damage_together(&[(item.object, Target::Player(chosen), n)]);
}

/// "scry 1. If that spell's mana value is 5 or greater, create a 4/4 blue and red Elemental creature token. If that spell's mana value
/// is 10 or greater, Zaffai deals 10 damage to an opponent chosen at random." The scry (CR 701.22a) comes first; the spell's mana value
/// (CR 202.3) is read as the ability resolves, and a token is created (CR 111.2) at 5 or more, 10 damage (CR 120.3) at 10 or more.
fn scry_then_by_that_spells_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::scry_one(g, item)?;
    g.end_sentence();
    let Target::Object(spell) = item.subject else { return Ok(()) };
    let mana_value = g.mana_value(spell);
    if mana_value >= 5 {
        tokens::create(g, item.controller, &tokens::ELEMENTAL_4_4_BLUE_RED, 1)?;
        g.end_sentence();
    }
    if mana_value >= 10 {
        damage_an_opponent_chosen_at_random(g, item, 10);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::MAGECRAFT_ABOUT_THAT_SPELL,
        scry_then_by_that_spells_mana_value,
        "Magecraft \u{2014} Whenever you cast or copy an instant or sorcery spell, scry 1. If that spell's mana value is 5 or greater, create a 4/4 blue and red Elemental creature token. If that spell's mana value is 10 or greater, Zaffai deals 10 damage to an opponent chosen at random.",
    )],
    ..oracle::ZAFFAI_THUNDER_CONDUCTOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELEMENTAL_4_4_BLUE_RED];
