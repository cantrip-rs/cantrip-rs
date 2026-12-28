use cantrip_api::*;
use cantrip_mechanics::{history, lands, statics, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your end step, if you gained 3 or more life this turn, create a 3/3 white Angel creature token with flying."
/// (CR 603.4, 119.3).
fn create_an_angel(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::ANGEL_3_3_FLYING, 1)?;
    Ok(())
}

/// "Put an enlightened counter on target Angel. It gains '...'": for good, whether or not the counter stays or was ever put there, and
/// whatever its subtypes become (the 2021-07-23 rulings; CR 611.2a).
fn enlighten(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(angel) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(angel, CounterKind::Enlightened, 1);
    g.end_sentence();
    let this = g.card_id(&CARD);
    g.add_effect(item.object, angel, EffectKind::AddAbility(AbilityRef::delayed(this, 0)), Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_END_STEP,
            create_an_angel,
            "At the beginning of your end step, if you gained 3 or more life this turn, create a 3/3 white Angel creature token with flying.",
        )
        .condition(history::you_gained_three_or_more_life_this_turn),
        ability(
            cost("{W}{W}{W}").and(TAP).and(EXILE_THIS),
            enlighten,
            "{W}{W}{W}, {T}, Exile The Book of Exalted Deeds: Put an enlightened counter on target Angel. It gains \"You can't lose the game and your opponents can't win the game.\" Activate only as a sorcery.",
        )
        .targets(&[target(targets::permanent_of_subtype::<{ lands::sub(Subtype::Angel) }>)])
        .sorcery_speed(),
    ],
    delayed: &[granted_game_end_rule(
        statics::you_cant_lose_the_game,
        statics::your_opponents_cant_win_the_game,
        "You can't lose the game and your opponents can't win the game.",
    )],
    ..oracle::THE_BOOK_OF_EXALTED_DEEDS
};

pub static EXTRA: &[&CardDef] = &[&tokens::ANGEL_3_3_FLYING];
