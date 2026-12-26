use cantrip_api::*;
use cantrip_mechanics::{attacking_creatures, copy, delayed, library, targets, tokens, triggers};
use cantrip_oracle as oracle;

fn create_a_monk(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::RED_MONK, 1)?;
    Ok(())
}

/// "Jaya deals damage equal to the number of attacking creatures to that creature" (CR 608.2h): counted as the ability resolves, and
/// nothing if the creature has left the battlefield (CR 400.7). Jaya is the source though she has left (CR 113.7a).
fn damage_for_the_attackers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(creature) = item.subject
        && g.is_on_battlefield(creature)
    {
        let attacking = attacking_creatures(g) as u32;
        g.damage(item.object, item.subject, attacking);
    }
    Ok(())
}

fn make_emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

// --- The emblem ---------------------------------------------------------------------------------------------------

/// "Whenever you cast a red instant or sorcery spell" (CR 603.2, 105.2): the colors it has on the stack.
fn you_cast_a_red_instant_or_sorcery(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::you_cast_instant_or_sorcery(q, me, event)?;
    matches!(event, Event::SpellCast { spell, .. } if q.chars(*spell).colors.has(q.words(me.source).color(Color::Red))).then_some(fired)
}

fn copy_it_twice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    copy::copy_the_cast_spell_times(g, item, 2)
}

pub static EMBLEM: CardDef = CardDef {
    name: "Jaya, Fiery Negotiator emblem",
    has_cost: false,
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_a_red_instant_or_sorcery),
        copy_it_twice,
        "Whenever you cast a red instant or sorcery spell, copy it twice. You may choose new targets for the copies.",
    )],
    text: "Whenever you cast a red instant or sorcery spell, copy it twice. You may choose new targets for the copies.",
    ..CardDef::BLANK
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), create_a_monk, "+1: Create a 1/1 red Monk creature token with prowess."),
        ability(
            loyalty(-1),
            library::exile_top_choose_one_play_this_turn::<2>,
            "\u{2212}1: Exile the top two cards of your library. Choose one of them. You may play that card this turn.",
        ),
        ability(
            loyalty(-2),
            delayed::this_turn_watching_target_0,
            "\u{2212}2: Choose target creature an opponent controls. Whenever you attack this turn, Jaya deals damage equal to the number of attacking creatures to that creature.",
        )
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
        ability(
            loyalty(-8),
            make_emblem,
            "\u{2212}8: You get an emblem with \"Whenever you cast a red instant or sorcery spell, copy it twice. You may choose new targets for the copies.\"",
        ),
    ],
    delayed: &[triggered(
        triggers::YOU_ATTACK,
        damage_for_the_attackers,
        "Whenever you attack this turn, Jaya deals damage equal to the number of attacking creatures to that creature.",
    )],
    ..oracle::JAYA_FIERY_NEGOTIATOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::RED_MONK, &EMBLEM];
