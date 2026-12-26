use cantrip_api::*;
use cantrip_mechanics::{choose, delayed, effects, hand, select, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever an opponent attacks one or more planeswalkers you control" (CR 508.1b, 508.3a, 603.2c): one attack declaration
/// triggers it once, however many creatures attack however many of them.
fn opponent_attacks_a_planeswalker_you_control(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Attacks { attacker, defender: Target::Object(walker), .. } = event else { return None };
    let opponent = q.controller(*attacker);
    let attacked = q.state().opponents(me.controller).any(|p| p == opponent)
        && q.controller(*walker) == me.controller
        && q.chars(*walker).is(CardType::Planeswalker);
    if attacked { Fired::PLAIN } else { None }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ATTACKS, opponent_attacks_a_planeswalker_you_control),
            effects::put_loyalty_counter_on_each_planeswalker_you_control,
            "Whenever an opponent attacks one or more planeswalkers you control, put a loyalty counter on each planeswalker you control.",
        )
        .once_per_batch(),
        triggered(
            when_asked(EventMask::BECAME_TARGET, triggers::permanent_you_control_targeted_by_an_opponent),
            effects::may_draw_a_card,
            "Whenever a permanent you control becomes the target of a spell or ability an opponent controls, you may draw a card.",
        ),
    ],
    back: Some(&BACK),
    ..oracle::MILA_CRAFTY_COMPANION
};

/// +1: "You may discard a card. If you do, draw a card. If a creature card was discarded this way, draw two cards instead."
/// (CR 608.2c, 608.2d): the card discarded is judged where the discard put it (CR 701.9c).
fn may_discard_to_draw_one_or_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let in_hand = g.state().zone(Zone::hand(you)).to_vec();
    let chosen = choose::select(g, you, item.object, Purpose::Discard, in_hand, select::cards(select::up_to(1)))?;
    let discarded = g.discard_together(&chosen);
    if discarded.is_empty() {
        return Ok(());
    }
    g.end_sentence();
    let creature = discarded.iter().any(|&card| hand::discarded_chars(g, card).is_some_and(|c| c.is(CardType::Creature)));
    g.draw(you, if creature { 2 } else { 1 });
    Ok(())
}

/// −2: "Return target creature card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of your next
/// upkeep." (CR 611.2c, 603.7): haste for as long as it stays, and the exile finds only the creature that returned (CR 603.7c).
fn return_with_haste_until_your_next_upkeep(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let creature = g.put_onto_battlefield(card, you, false)?;
    if !g.is_on_battlefield(creature) {
        return Ok(());
    }
    g.end_sentence();
    effects::gain_haste(g, item.object, creature);
    g.end_sentence();
    g.delayed_trigger(
        DelayedWhen::Step { step: Step::Upkeep, on_turn_of: Some(you) },
        item.object,
        you,
        AbilityRef::delayed(item.ability.card, 0),
        Target::Object(creature),
    );
    Ok(())
}

/// −7: "You get an emblem with ..." (CR 114.2).
fn emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

pub static EMBLEM: CardDef = CardDef {
    name: "Lukka, Wayward Bonder emblem",
    has_cost: false,
    abilities: &[triggered(
        triggers::CREATURE_YOU_CONTROL_ENTERS,
        effects::that_creature_deals_damage_equal_to_its_power_to_first_target,
        "Whenever a creature you control enters, it deals damage equal to its power to any target.",
    )
    .targets(&[targets::ANY])],
    text: "Whenever a creature you control enters, it deals damage equal to its power to any target.",
    ..CardDef::BLANK
};

pub static BACK: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            may_discard_to_draw_one_or_two,
            "+1: You may discard a card. If you do, draw a card. If a creature card was discarded this way, draw two cards instead.",
        ),
        ability(
            loyalty(-2),
            return_with_haste_until_your_next_upkeep,
            "\u{2212}2: Return target creature card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of your next upkeep.",
        )
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD]),
        ability(
            loyalty(-7),
            emblem,
            "\u{2212}7: You get an emblem with \"Whenever a creature you control enters, it deals damage equal to its power to any target.\"",
        ),
    ],
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile it at the beginning of your next upkeep.")],
    ..oracle::LUKKA_WAYWARD_BONDER
};

pub static EXTRA: &[&CardDef] = &[&EMBLEM];
