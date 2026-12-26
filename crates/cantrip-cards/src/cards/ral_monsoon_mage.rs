use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, exile_and_return_transformed, history, targets, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast an instant or sorcery spell during your turn" (CR 603.2, 102.1).
fn you_cast_one_on_your_turn(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    if q.state().turn.active == me.controller { triggers::you_cast_instant_or_sorcery(q, me, event) } else { None }
}

const EXILE_RAL: Question =
    Question::new("ExileAndTransform", "exile Ral and return him transformed?", "He returns to the battlefield under his owner's control", "Exile him", "Leave him");

/// "Flip a coin. If you lose the flip, Ral deals 1 damage to you. If you win the flip, you may exile Ral. If you do, return him to the
/// battlefield transformed under his owner's control." (CR 705.2, 712.11a): once he has left the battlefield, winning does nothing and
/// losing still deals the damage (the ruling, CR 113.7a).
fn flip_a_coin(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let won = g.flip_coin(item.controller);
    g.end_sentence();
    if !won {
        g.damage(item.object, Target::Player(item.controller), 1);
    } else if g.is_on_battlefield(item.object) && effects::ask_may(g, item.controller, item.object, Purpose::Ask(&EXILE_RAL))? {
        let owner = g.obj(item.object).owner;
        exile_and_return_transformed(g, item.object, owner)?;
    }
    Ok(())
}

// --- Ral, Leyline Prodigy ------------------------------------------------------------------------------------------

/// "Ral enters with an additional loyalty counter on him for each instant and sorcery spell you've cast this turn." (CR 614.1c): every
/// one cast, countered or still on the stack (the ruling).
fn enters(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    entering.counters[CounterKind::Loyalty as usize] += history::instants_and_sorceries_cast_this_turn(g, entering.controller) as i32;
    Ok(())
}

/// The spells of the player the effect was made for (`EffectKind::SpellCostChange`) that are instants or sorceries.
fn instants_and_sorceries_less(q: &dyn Query, _: ObjectId, _: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    match costed {
        Costed::Spell(spell) if q.chars(spell).is(CardType::Instant) || q.chars(spell).is(CardType::Sorcery) => CostDelta::less(1),
        _ => CostDelta::NONE,
    }
}

/// "+1: Until your next turn, instant and sorcery spells you cast cost {1} less to cast." (CR 611.2a, 601.2f): the effect is on the
/// player, whether or not Ral stays.
fn plus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let kind = EffectKind::SpellCostChange { card: item.ability.card, index: 0, player: you, value: 0 };
    g.add_player_effect(you, item.object, kind, Duration::UntilNextTurnOf(you));
    Ok(())
}

/// "−2: Ral deals 2 damage divided as you choose among one or two targets. Draw a card if you control a blue permanent other than
/// Ral." (CR 601.2d, 105.2)
fn minus_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_divided_among_targets(g, item)?;
    g.end_sentence();
    let blue = g.words(item.object).color(Color::Blue);
    if g.permanents_of(item.controller).into_iter().any(|id| id != item.object && g.chars(id).colors.has(blue)) {
        g.draw(item.controller, 1);
    }
    Ok(())
}

/// "−8: Exile the top eight cards of your library. You may cast instant and sorcery spells from among them this turn without paying
/// their mana costs." (CR 406.2, 118.9): each at the time it could normally be cast (the ruling). A card that is neither but whose
/// Adventure is one may be cast as that Adventure alone (CR 716.3a). A card whose Omen or whose back face alone is one is not offered:
/// `PlayGrant` can limit a permission to the Adventure, but not to another face.
fn minus_eight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let instant_or_sorcery = |types: TypeSet| types.has(CardType::Instant) || types.has(CardType::Sorcery);
    let cards = top_of_library(g, item.controller, 8);
    let exiled = g.exile_all(&cards);
    g.end_sentence();
    for card in exiled {
        let as_itself = instant_or_sorcery(g.chars(card).types);
        let as_adventure = g.card(g.obj(card).card).adventure.is_some_and(|adventure| instant_or_sorcery(adventure.types));
        if as_itself || as_adventure {
            let grant = PlayGrant { instead: Some(ManaCost::ZERO), expiry: Expiry::EndOfTurn, adventure_only: !as_itself, ..PlayGrant::CAST };
            g.allow_play(card, item.controller, grant);
        }
    }
    Ok(())
}

pub static BACK: CardDef = CardDef {
    enters: Some(enters),
    abilities: &[
        ability(loyalty(1), plus_one, "+1: Until your next turn, instant and sorcery spells you cast cost {1} less to cast."),
        ability(loyalty(-2), minus_two, "\u{2212}2: Ral deals 2 damage divided as you choose among one or two targets. Draw a card if you control a blue permanent other than Ral.")
            .targets(&[targets::ANY.between(1, 2)])
            .divide(Divide { total: 2, reads: None }),
        ability(loyalty(-8), minus_eight, "\u{2212}8: Exile the top eight cards of your library. You may cast instant and sorcery spells from among them this turn without paying their mana costs."),
    ],
    lasting_cost_changes: &[LastingCostChange {
        text: "Until your next turn, instant and sorcery spells you cast cost {1} less to cast.",
        change: instants_and_sorceries_less,
        next: None,
    }],
    ..oracle::RAL_LEYLINE_PRODIGY
};

pub static CARD: CardDef = CardDef {
    cost_changes: &[cost_reduction::instants_and_sorceries_you_cast_cost_less::<1>],
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_one_on_your_turn),
        flip_a_coin,
        "Whenever you cast an instant or sorcery spell during your turn, flip a coin. If you lose the flip, Ral deals 1 damage to you. If you win the flip, you may exile Ral. If you do, return him to the battlefield transformed under his owner's control.",
    )],
    back: Some(&BACK),
    ..oracle::RAL_MONSOON_MAGE
};
