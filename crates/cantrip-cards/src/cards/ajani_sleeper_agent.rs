use cantrip_api::*;
use cantrip_mechanics::{compleated::COMPLEATED, effects, targets, tokens, top_of_library};
use cantrip_oracle as oracle;

const PUT_ON_BOTTOM: Question = Question::new(
    "PutTopOnBottom",
    "put it on the bottom of your library?",
    "The card you revealed stays on top of your library if you don't",
    "Put it on the bottom",
    "Leave it on top",
);

/// "Reveal the top card of your library. If it's a creature or planeswalker card, put it into your hand. Otherwise, you may put it
/// on the bottom of your library." (CR 701.20a, 401.4.) An empty library reveals nothing; a card left alone stays on top.
fn reveal_the_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(&top) = top_of_library(g, you, 1).first() else { return Ok(()) };
    g.begin_effect_reveal(you, &[top]);
    let card = g.chars(top);
    if card.is(CardType::Creature) || card.is(CardType::Planeswalker) {
        g.return_to_hand_revealed(&[top]);
    } else if effects::ask_may(g, you, item.object, Purpose::Ask(&PUT_ON_BOTTOM))? {
        g.arrange_library(you, &[], &[top]);
    }
    g.end_effect_reveal(&[top]);
    Ok(())
}

/// "Distribute three +1/+1 counters among up to three target creatures. They gain vigilance until end of turn." (CR 601.2d,
/// 608.2c): "they" are the targets that are still legal (CR 608.2b).
fn distribute_and_gain_vigilance(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::distribute_plus_one_counters(g, item)?;
    instruction(g, |g| {
        for slot in 0..item.target_count as usize {
            if let Some(creature) = targets::object(g, item, slot) {
                effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Vigilance);
            }
        }
    });
    Ok(())
}

/// "Whenever you cast a creature or planeswalker spell" (CR 603.2, 601.2i): read as the spell stands on the stack; a copy is not
/// cast (CR 707.10), and a spell that is both is cast once.
fn you_cast_a_creature_or_planeswalker_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller => {
            let types = q.chars(*spell);
            (types.is(CardType::Creature) || types.is(CardType::Planeswalker)).then_some(Fired { subject: Target::None, data: [0, 0] })
        }
        _ => None,
    }
}

/// "Target opponent gets two poison counters." (CR 122.1f).
fn two_poison_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(opponent) = targets::player(g, item, 0) {
        g.give_poison(opponent, 2);
    }
    Ok(())
}

pub static EMBLEM: CardDef = CardDef {
    name: "Ajani, Sleeper Agent emblem",
    has_cost: false,
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_a_creature_or_planeswalker_spell),
        two_poison_counters,
        "Whenever you cast a creature or planeswalker spell, target opponent gets two poison counters.",
    )
    .targets(&[targets::OPPONENT])],
    text: "Whenever you cast a creature or planeswalker spell, target opponent gets two poison counters.",
    ..CardDef::BLANK
};

/// "You get an emblem with ..." (CR 114.2).
fn emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    replacements: &[COMPLEATED],
    abilities: &[
        ability(
            loyalty(1),
            reveal_the_top_card,
            "+1: Reveal the top card of your library. If it's a creature or planeswalker card, put it into your hand. Otherwise, you may put it on the bottom of your library.",
        ),
        ability(
            loyalty(-3),
            distribute_and_gain_vigilance,
            "\u{2212}3: Distribute three +1/+1 counters among up to three target creatures. They gain vigilance until end of turn.",
        )
        .targets(&[targets::CREATURE.between(0, 3)])
        .divide(Divide { total: 3, reads: None }),
        ability(
            loyalty(-6),
            emblem,
            "\u{2212}6: You get an emblem with \"Whenever you cast a creature or planeswalker spell, target opponent gets two poison counters.\"",
        ),
    ],
    ..oracle::AJANI_SLEEPER_AGENT
};

pub static EXTRA: &[&CardDef] = &[&EMBLEM];
