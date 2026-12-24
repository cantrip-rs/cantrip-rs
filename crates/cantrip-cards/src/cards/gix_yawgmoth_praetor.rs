use cantrip_api::pay::{chosen, Act, Does, PayParts, PayRule, Payment, Zones};
use cantrip_api::*;
use cantrip_mechanics::play_during_resolution::{self, Play};
use cantrip_mechanics::{choose, select, targets, top_of_library, triggers};
use cantrip_oracle as oracle;

const PAY_LIFE_TO_DRAW: Question = Question::new("DrawCard", "pay {cost} to draw a card?", "", "Pay {cost}", "Don't pay");

/// "Its controller may pay 1 life. If they do, they draw a card." (CR 118.12, 119.4, 121.1): the controller of the creature that
/// dealt the combat damage (the trigger's subject, "its controller"), as the ability resolves. They are asked whether to pay 1
/// life; they draw one card only if they did. A player who has left the game draws nothing (CR 800.4a).
fn its_controller_may_pay_life_to_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let controller = g.controller(creature);
    if !g.state().in_game(controller) {
        return Ok(());
    }
    if g.may_pay(g.item_asker(item, controller), item.object, Cost::pay_life(1), &PAY_LIFE_TO_DRAW)? {
        g.draw(controller, 1);
    }
    Ok(())
}

/// "Discard X cards" as a cost (CR 701.9, 107.3a, 602.2b): X is announced with the activation, up to the cards in the payer's hand
/// (the source apart), and that many are discarded as the cost is paid (CR 601.2h). X may be 0, which discards nothing. The cards
/// are chosen as the cost is paid, from the hand the payer has then. Same rule as `chosen::DISCARD`, with X as its number.
static DISCARD_X: PayRule = PayRule {
    does: Does::new(Act::Remove, Zones::HAND, Zones::GRAVEYARD).counting().adding(),
    takes: chosen::of_hand,
    pay: chosen::DISCARD.pay,
    words: |_, p: &Payment| format!("Discard {} cards", p.n),
    governs: "the number of cards you discard",
    most: PayRule::COUNTS,
    ..PayRule::NOTHING
};

/// "Exile the top X cards of target opponent's library. You may play lands and cast spells from among cards exiled this way without
/// paying their mana costs." (CR 107.3, 608.2c, 118.9, 305.1, 601.2): the top X cards of the target opponent's library leave together,
/// face up (CR 406.3); a card that really reached exile (a replacement may keep one elsewhere) may then be played during this
/// resolution, one at a time, the controller choosing which and in what order, until they choose none or none can be played. A land is
/// played as a land play, only as far as the land plays allow (CR 305.1); a spell is cast without paying its mana cost (CR 118.9). The
/// permission lasts only as the ability resolves, as the text gives no other time. X of 0 exiles nothing; a target no longer legal
/// does nothing (CR 608.2b).
fn exile_x_and_play_free(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let you = item.controller;
    let top = top_of_library(g, opponent, item.x as usize);
    let mut exiled: Vec<ObjectId> = Vec::new();
    for card in g.exile_all(&top) {
        if g.obj(card).zone.is(ZoneKind::Exile) {
            exiled.push(card);
        }
    }
    let terms = CastTerms { instead: Some(ManaCost::ZERO), caster: Some(you), ..CastTerms::default() };
    loop {
        let mut playable: Vec<ObjectId> = Vec::new();
        for &card in &exiled {
            if !play_during_resolution::ways(g, card, you, terms).is_empty() {
                playable.push(card);
            }
        }
        let Some(&card) = choose::select(g, you, item.object, Purpose::CastFree, playable, select::cards(select::up_to(1)))?.first() else { break };
        let plays = play_during_resolution::ways(g, card, you, terms);
        match play_during_resolution::choose(g, you, card, &plays)? {
            Some(Play::Land(way)) => drop(g.play_land_during_resolution_by(card, you, way)?),
            Some(Play::Cast(way)) => drop(g.cast_during_resolution_as(card, CastTerms { way: Some(way), ..terms })?),
            None => break,
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::DAMAGE, triggers::any_creature_deals_combat_damage_to_an_opponent_of_yours),
            its_controller_may_pay_life_to_draw,
            "Whenever a creature deals combat damage to one of your opponents, its controller may pay 1 life. If they do, they draw a card.",
        ),
        ability(
            cost("{4}{B}{B}{B}").and(Cost { parts: PayParts::one_x(&DISCARD_X), ..Cost::NONE }),
            exile_x_and_play_free,
            "{4}{B}{B}{B}, Discard X cards: Exile the top X cards of target opponent's library. You may play lands and cast spells from among cards exiled this way without paying their mana costs.",
        )
        .targets(&[targets::OPPONENT]),
    ],
    ..oracle::GIX_YAWGMOTH_PRAETOR
};
