use cantrip_api::*;
use cantrip_mechanics::{effects, history, library, select, triggers};
use cantrip_oracle as oracle;

/// "You may sacrifice another creature. If you do, add an amount of {R} equal to the sacrificed creature's power. Until end of
/// combat, you don't lose this mana as steps end." (CR 701.21a, 608.2h, 106.4): all as this ability resolves, so nobody can respond
/// between the sacrifice and the mana. The power is the creature's as it last existed on the battlefield, none for a negative one.
fn may_sacrifice_another_creature_for_red_mana(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let rule = select::another_creature_permanents(select::up_to(1));
    let Some(&card) = effects::may_sacrifice(g, you, item.object, rule)?.objects().first() else { return Ok(()) };
    let power = history::power_of_sacrificed_permanent(g, card).max(0);
    g.add_mana_until_end_of_combat(you, Mana::R, power as u32);
    Ok(())
}

/// "Exile the top card of each opponent's library. Until end of turn, you may play one of those cards without paying its mana
/// cost." (CR 701.13a, 601.3, 118.9): which one is chosen by playing it, so all of them may be played until one has been, a land
/// as the turn's land play (CR 305.1). The permission is about "those cards" alone, so they are linked to the first of them, a key
/// no other time this ability resolves shares: each activation's permission is used up by its own play.
fn exile_top_each_opponent_may_play_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let exiled = library::each_opponent_exiles_top(g, item.controller, 1);
    let Some(&first) = exiled.first() else { return Ok(()) };
    let those_cards = Linked { object: first, ..g.linked(item) };
    g.link_exiled(&exiled, those_cards);
    let grant = PlayGrant { instead: Some(ManaCost::ZERO), lands: true, expiry: Expiry::EndOfTurn, ..PlayGrant::CAST };
    g.allow_play_exiled_with(those_cards, item.controller, grant, true);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            may_sacrifice_another_creature_for_red_mana,
            "Whenever Fire Lord Ozai attacks, you may sacrifice another creature. If you do, add an amount of {R} equal to the sacrificed creature's power. Until end of combat, you don't lose this mana as steps end.",
        ),
        ability(
            cost("{6}"),
            exile_top_each_opponent_may_play_one,
            "{6}: Exile the top card of each opponent's library. Until end of turn, you may play one of those cards without paying its mana cost.",
        ),
    ],
    ..oracle::FIRE_LORD_OZAI
};
